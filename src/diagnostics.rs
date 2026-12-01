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
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_LOG_BYTES: u64 = 1024 * 1024;
static ACTIVE_LOG: OnceLock<Arc<Mutex<File>>> = OnceLock::new();

#[derive(Clone)]
struct FileLayer {
    file: Arc<Mutex<File>>,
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

        if let Ok(mut file) = self.file.lock() {
            let _ = file.write_all(line.as_bytes());
            let _ = file.flush();
        }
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
    if fs::metadata(&path).map(|m| m.len() > MAX_LOG_BYTES).unwrap_or(false) {
        let _ = fs::remove_file(&path);
    }

    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .ok()?;
    let file = Arc::new(Mutex::new(file));
    let _ = ACTIVE_LOG.set(file.clone());

    if let Ok(mut output) = file.lock() {
        let _ = writeln!(
            output,
            "\n=== Rust Craft Developer Diagnostics ===\nlog_path={}\n",
            path.display()
        );
        let _ = output.flush();
    }

    Some(Box::new(FileLayer { file }))
}

pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(file) = ACTIVE_LOG.get() {
            if let Ok(mut output) = file.lock() {
                let _ = writeln!(output, "[PANIC] {info}");
                let _ = output.flush();
            }
        }
        previous(info);
    }));
}

pub fn startup_diagnostics() {
    install_panic_hook();
    info!("Developer diagnostics file logger initialized");
    info!("Android build diagnostics enabled; system-wide logcat is not accessible to this app");
    info!("Rust Craft startup completed; collecting Bevy, Rust, renderer and wgpu tracing events");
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
