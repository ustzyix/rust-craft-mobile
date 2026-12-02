//! File-backed diagnostics for the developer APK only.
use bevy::log::{tracing_subscriber::{layer::Context, Layer}, BoxedLayer};
use bevy::utils::tracing::{self, field::{Field, Visit}, Subscriber};
use bevy::prelude::*;
use std::{
    fmt::Write as FmtWrite,
    fs::{self, File, OpenOptions},
    io::Write,
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock},
    sync::atomic::{AtomicBool, Ordering},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const MAX_LOG_BYTES: u64 = 1024 * 1024;
const LIMIT_MARKER: &[u8] =
    b"[WARN] diagnostics log reached the 1 MiB limit; further events omitted\n";
static ACTIVE_LOG: OnceLock<Arc<LogSink>> = OnceLock::new();
static SESSION_START: OnceLock<Instant> = OnceLock::new();

struct LogSink {
    file: Mutex<File>,
    stopped: AtomicBool,
}

impl LogSink {
    fn write_line(&self, line: &[u8]) {
        if self.stopped.load(Ordering::Relaxed) {
            return;
        }

        let Ok(mut file) = self.file.lock() else {
            self.stopped.store(true, Ordering::Relaxed);
            return;
        };

        let current_size = match file.metadata() {
            Ok(metadata) => metadata.len(),
            Err(_) => {
                self.stopped.store(true, Ordering::Relaxed);
                return;
            }
        };

        if current_size >= MAX_LOG_BYTES {
            self.stopped.store(true, Ordering::Relaxed);
            return;
        }

        let remaining = MAX_LOG_BYTES - current_size;
        if line.len() as u64 <= remaining {
            if file.write_all(line).is_err() || file.flush().is_err() {
                self.stopped.store(true, Ordering::Relaxed);
            }
            return;
        }

        if LIMIT_MARKER.len() as u64 <= remaining {
            let _ = file.write_all(LIMIT_MARKER);
            let _ = file.flush();
        }
        self.stopped.store(true, Ordering::Relaxed);
    }
}

#[derive(Clone)]
struct FileLayer {
    sink: Arc<LogSink>,
}

impl<S: Subscriber> Layer<S> for FileLayer {
    fn on_event(&self, event: &tracing::Event<'_>, _ctx: Context<'_, S>) {
        let metadata = event.metadata();
        let mut visitor = EventVisitor::default();
        event.record(&mut visitor);

        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let mut line = format!(
            "[{elapsed}] {:<5} {}",
            metadata.level(),
            metadata.target()
        );
        if !visitor.0.is_empty() {
            let _ = write!(line, " {}", visitor.0);
        }
        line.push('\n');

        self.sink.write_line(line.as_bytes());
    }
}

#[derive(Default)]
struct EventVisitor(String);

impl Visit for EventVisitor {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if !self.0.is_empty() {
            self.0.push(' ');
        }
        let _ = write!(self.0, "{}={value:?}", field.name());
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        if !self.0.is_empty() {
            self.0.push(' ');
        }
        let _ = write!(self.0, "{}={value}", field.name());
    }
}

pub fn custom_layer(_app: &mut App) -> Option<BoxedLayer> {
    let directory = diagnostics_directory()?;
    if fs::create_dir_all(&directory).is_err() {
        return None;
    }

    let path = directory.join("rustcraft.log");
    // Start a clean, independently bounded log for each app launch.
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&path)
        .ok()?;
    let sink = Arc::new(LogSink {
        file: Mutex::new(file),
        stopped: AtomicBool::new(false),
    });
    let _ = ACTIVE_LOG.set(sink.clone());

    let header = format!(
        "\n=== Rust Craft Developer Diagnostics ===\nlog_path={}\nlog_limit_bytes={}\nsession_start_unix_ms={}\n\n",
        path.display(),
        MAX_LOG_BYTES,
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
    );
    sink.write_line(header.as_bytes());

    Some(Box::new(FileLayer { sink }))
}


/// Records only meaningful window/app lifecycle transitions for overlay diagnosis.
/// This intentionally avoids per-frame logging and does not inspect or alter rendering state.
pub fn capture_window_events(mut events: EventReader<bevy::window::WindowEvent>) {
    for event in events.read() {
        let relevant = matches!(
            event,
            bevy::window::WindowEvent::AppLifecycle(_)
                | bevy::window::WindowEvent::WindowFocused(_)
                | bevy::window::WindowEvent::WindowResized(_)
                | bevy::window::WindowEvent::WindowScaleFactorChanged(_)
                | bevy::window::WindowEvent::WindowBackendScaleFactorChanged(_)
                | bevy::window::WindowEvent::WindowOccluded(_)
                | bevy::window::WindowEvent::WindowCreated(_)
                | bevy::window::WindowEvent::WindowDestroyed(_)
        );

        if relevant {
            let monotonic_ms = SESSION_START
                .get()
                .map(|start| start.elapsed().as_millis() as u64)
                .unwrap_or_default();

            info!(
                target: "rust_craft_mobile::overlay_diagnostics",
                monotonic_ms,
                event = ?event,
                "window/app lifecycle transition"
            );
        }
    }
}

pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(sink) = ACTIVE_LOG.get() {
            let line = format!("[PANIC] {info}\n");
            sink.write_line(line.as_bytes());
        }
        previous(info);
    }));
}

pub fn startup_diagnostics() {
    let _ = SESSION_START.set(Instant::now());
    install_panic_hook();
    info!("Developer diagnostics file logger initialized");
    info!("Android build diagnostics enabled; system-wide logcat is not accessible to this app");
    info!("Rust Craft startup completed; collecting Bevy, Rust, renderer and wgpu tracing events");
    info!("A fresh diagnostics log is created for this launch and capped at 1 MiB");
}

#[cfg(target_os = "android")]
fn diagnostics_directory() -> Option<PathBuf> {
    use jni::{
        objects::{JObject, JString},
        JavaVM,
    };

    let context = ndk_context::android_context();
    let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;

    // ndk-context owns this context reference for the process lifetime.
    let context_object = unsafe { JObject::from_raw(context.context() as jni::sys::jobject) };
    let null = JObject::null();
    let external_dir = env
        .call_method(
            &context_object,
            "getExternalFilesDir",
            "(Ljava/lang/String;)Ljava/io/File;",
            &[jni::objects::JValue::Object(&null)],
        )
        .ok()?
        .l()
        .ok()?;
    let base_dir = if external_dir.is_null() {
        env.call_method(&context_object, "getFilesDir", "()Ljava/io/File;", &[])
            .ok()?
            .l()
            .ok()?
    } else {
        external_dir
    };
    let path_object = env
        .call_method(&base_dir, "getAbsolutePath", "()Ljava/lang/String;", &[])
        .ok()?
        .l()
        .ok()?;
    let path = JString::from(path_object);
    let path: String = env.get_string(&path).ok()?.into();

    // Do not release ndk-context's process-lifetime reference as a local JNI reference.
    std::mem::forget(context_object);
    Some(PathBuf::from(path).join("diagnostics"))
}

#[cfg(not(target_os = "android"))]
fn diagnostics_directory() -> Option<PathBuf> {
    Some(std::env::temp_dir().join("rustcraft-diagnostics"))
}


/// Snapshot of the public Bevy/wgpu surface state after Bevy has acquired the
/// current frame. This observes successful acquisitions only; unrecoverable
/// acquisition errors are retained by the existing panic hook.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceSnapshot {
    has_frame: bool,
    suboptimal: Option<bool>,
    width: u32,
    height: u32,
    present_mode: String,
    format: Option<String>,
}

/// Logs only changes in the acquired-surface state. Runs after Bevy's
/// prepare_windows system and does not configure, acquire, submit, or present
/// any GPU resources itself.
pub fn capture_surface_status(
    windows: Res<bevy::render::view::ExtractedWindows>,
    mut previous: Local<std::collections::HashMap<Entity, SurfaceSnapshot>>,
) {
    for (entity, window) in windows.iter() {
        let suboptimal = window
            .swap_chain_texture
            .as_ref()
            .map(|texture| texture.suboptimal);
        let snapshot = SurfaceSnapshot {
            has_frame: window.swap_chain_texture.is_some(),
            suboptimal,
            width: window.physical_width,
            height: window.physical_height,
            present_mode: format!("{:?}", window.present_mode),
            format: window
                .swap_chain_texture_format
                .as_ref()
                .map(|format| format!("{format:?}")),
        };

        if previous.get(entity) != Some(&snapshot) {
            let monotonic_ms = SESSION_START
                .get()
                .map(|start| start.elapsed().as_millis() as u64)
                .unwrap_or_default();

            info!(
                target: "rust_craft_mobile::surface_diagnostics",
                monotonic_ms,
                window = ?entity,
                has_frame = snapshot.has_frame,
                suboptimal = ?snapshot.suboptimal,
                width = snapshot.width,
                height = snapshot.height,
                present_mode = %snapshot.present_mode,
                format = ?snapshot.format,
                "surface acquisition state changed"
            );
            previous.insert(*entity, snapshot);
        }
    }
}
