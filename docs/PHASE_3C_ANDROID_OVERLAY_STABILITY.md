# Phase 3C — Android Overlay Rendering Stability

Status: INVESTIGATION PLAN — issue reproduced by user across all three APK variants; root cause not yet isolated  
Date: 2026-12-02  
Scope: Android 13 target device, Bevy 0.15, winit/NativeActivity, Vulkan presentation

## 1. Observed behavior

The user reports:
- Normal APK: green flicker / green image corruption appears when another app is displayed over Rust Craft.
- Developer APK: same symptom.
- GPU Diagnostic APK: same symptom.
- Reproduction example: open YouTube Picture-in-Picture over the running game.
- With no other app/window overlaying the game, rendering appears normal.

This is cross-build evidence from one target device and one reported overlay scenario. It does not establish that all Android devices or all overlay types are affected.

## 2. Initial assessment

Because the symptom is shared by Normal, Developer, and GPU Diagnostic builds, it should not initially be attributed to the GPU diagnostic's atlas shader or texture-array shader. The three builds share the Android application shell and much of the Bevy/wgpu/winit/Vulkan presentation path.

Candidate areas, in investigation order:
1. Android window lifecycle and visibility/focus transitions while PiP is shown.
2. Vulkan surface and swapchain lifecycle, including resize / surface reconfiguration / present behavior.
3. Bevy/winit handling of Android app lifecycle and window events.
4. Device GPU driver / Android compositor interaction.
5. Renderer-specific shader or texture defects only if evidence shows the corruption is present in rendered content before composition.

The configured primary window on main uses Bevy `WindowMode::BorderlessFullscreen(MonitorSelection::Primary)`. This is a useful configuration point to review, but is not proven to be the cause. Do not change window mode as an unverified workaround.

## 3. Guardrails

- Keep this investigation isolated from `main` and production renderer code.
- Do not change Atlas vs Texture Array selection based on this symptom.
- Do not disable Picture-in-Picture, overlays, notifications, or Android system features as a product workaround without evidence and explicit review.
- Do not alter Normal/Developer/GPU Diagnostic behavior until a reproducible fix is identified.
- Preserve the existing full-screen/touch-control behavior.
- Do not claim a fix from CI alone; this requires physical-device validation.
- Keep PR #22 and its GPU sampling acceptance gate independent.

## 4. Reproduction protocol

Use the same device, orientation, scene, and APK build for each run. Record the build SHA and device/OS details.

| Case | Procedure | Expected observation |
|---|---|---|
| A — baseline | Launch game; no overlay for 60 seconds | No green flicker/corruption |
| B — PiP active | Open YouTube PiP over the game for 60 seconds | Record onset, affected region, cadence |
| C — PiP enter/exit | Enter PiP, dismiss it, repeat 5 times | Record whether corruption begins or persists after transitions |
| D — app switch | Switch to another app and return to game | Record recovery, black/green frames, freeze |
| E — orientation | Repeat baseline and PiP in portrait and landscape if supported | Identify orientation dependence |
| F — alternate overlay | If available, test a non-video floating window | Distinguish PiP/video path from generic overlay |
| G — recovery | Remove overlay and wait 30 seconds | Confirm whether rendering recovers without app restart |

Do not run all cases simultaneously; isolate one variable at a time.

## 5. Evidence to collect

### User-visible evidence
- Short screen recording showing baseline, PiP activation, corruption, and PiP dismissal.
- Whether green corruption covers the whole frame, only the area behind PiP, or appears as intermittent horizontal/rectangular regions.
- Whether audio/game simulation continues and whether touch controls remain responsive.
- Whether the image recovers immediately when PiP is dismissed.

### Developer diagnostics
The current app-specific tracing log is useful for Bevy/wgpu events but is not system-wide Logcat and cannot guarantee capture of native driver/compositor messages. For a diagnostic build, collect:
- app lifecycle / focus / window-size events where Bevy exposes them;
- wgpu surface configuration and present-related warnings/errors;
- device-lost / surface-lost / swapchain recreation events;
- timestamps correlated with PiP enter/exit.

If app tracing does not expose Android lifecycle transitions, use an externally collected Android bug report or filtered Logcat from a developer workstation, with the user's consent. Do not imply the app can read other apps' logs.

## 6. Investigation sequence

1. Inspect the exact Bevy 0.15 / winit Android lifecycle path and current window configuration.
2. Determine whether PiP causes window size, scale factor, visibility, focus, or surface changes on this device.
3. Correlate user-visible corruption with app/wgpu diagnostics and, if available, system Logcat.
4. Build a minimal isolated experiment on a branch: lifecycle event logging only, with no rendering behavior changes.
5. If evidence points to swapchain/window reconfiguration, create a separate narrowly scoped candidate fix and document the hypothesis.
6. Build all affected APK variants and perform the full device reproduction protocol.
7. Accept only if repeated PiP enter/exit and app-switch tests show no green flicker, no persistent corruption, no crash/freeze, and normal full-screen/touch behavior.

## 7. Exit criteria

- Root cause is supported by correlated evidence, or the remaining uncertainty is explicitly documented.
- Any candidate fix is isolated, reviewed, exact-head CI verified, and tested on the target device.
- Normal, Developer, and GPU Diagnostic variants are all checked.
- Baseline rendering, touch input, and recovery after overlay dismissal remain correct.
- No production change or merge occurs without the user's explicit approval.

## 8. Current conclusion

The issue is a confirmed cross-build overlay-triggered rendering symptom on the user's device. The responsible layer is not yet proven. Android lifecycle / Vulkan surface-swapchain / compositor interaction is the leading investigation area; Borderless Fullscreen is a configuration to inspect, not an established root cause.


## 9. Supplemental video review — 2026-12-02

The user supplied a secondary analysis based on frame inspection of two recordings:
- `1000176271.mp4` — GPU Diagnostic scene, approximately 3.42 seconds.
- `1000176272.mp4` — main 3D Voxel scene, approximately 3.05 seconds.

The following are observations reported from those recordings, not independently re-measured in this repository review:

### 9.1 Reported frame observations

- In `1000176271.mp4`, YouTube PiP is already visible at the beginning. The GPU Diagnostic scene is reported visually normal in sampled frames at 00:00, 00:01, and 00:02.
- In `1000176272.mp4`, at 00:00 the game viewport is reported covered by a repeating diagonal green/yellow mosaic. Both the 3D scene and touch HUD are absent in that sampled frame, while PiP and Android status bar remain visible.
- At 00:01 and 00:02, the 3D scene and touch HUD are reported restored while PiP remains visible.
- Neither recording reportedly captures the transition immediately before PiP appears or the moment PiP is dismissed.

### 9.2 Evidence interpretation and limits

The recordings strengthen the finding that the symptom can be transient and can affect the complete game viewport while Android UI outside the game remains visible. Recovery while PiP remains open means the mere continued presence of PiP is not sufficient to keep the corruption active.

These visual observations do **not** prove that the fault is inside the game's Surface rather than in a composition/presentation stage affecting that layer. They also do not identify the buffer format, memory contents, tiling/compression mode, swapchain state, or synchronization state.

The green/yellow pattern is not sufficient evidence to diagnose UBWC metadata/tiling mismatch, uninitialized GPU memory, stale swapchain images, or a semaphore/fence race. Those remain hypotheses only.

### 9.3 Technical terminology safeguards

- Treat `wgpu::Surface` acquisition/configuration/presentation events as the relevant API-level concepts. Do not assume an Android `SurfaceTexture::Suboptimal` event exists; verify the exact API and crate versions before proposing instrumentation.
- Do not prescribe `LoadOp::Clear`, `PresentMode::Fifo`, or `CompositeAlphaMode::Opaque` as fixes until the actual render-pass and surface configuration paths have been inspected and the suspected failure mode is evidenced.
- Vulkan validation layers may help with API misuse and synchronization diagnostics, but their availability and coverage on the target Android device/build must be verified. A clean validation log would not rule out compositor or vendor-driver defects.
- SurfaceFlinger composition details, if obtainable on the device, should be treated as corroborating evidence rather than assumed to be accessible from the app itself.

### 9.4 Updated investigation priorities

1. Add observation-only timestamps for Android app/window lifecycle events exposed to the app, Bevy window focus/resize/scale-factor events, and wgpu surface configure/acquire/present outcomes where supported by the exact dependency versions.
2. Correlate those timestamps with a recording that captures PiP activation and the transient bad frame.
3. Compare PiP with a non-video floating overlay, and compare interaction while game focus is retained versus transferred to PiP.
4. Collect system Logcat / SurfaceFlinger diagnostics only through an appropriate developer/debug workflow and with the user's participation; do not claim the app can inspect other apps' private logs.
5. Keep all behavior-changing fixes deferred until a specific lifecycle, surface, synchronization, or compositor failure is supported by evidence.

### 9.5 Updated conclusion

The supplied video analysis raises confidence in a transient full-game-viewport presentation/rendering failure associated with the PiP-active scenario. It does not establish the failing subsystem or root cause. Continue with instrumentation and controlled reproduction only; no renderer, window-mode, swapchain-policy, or shader changes are authorized by this evidence alone.


## 10. Read-only source and build audit — 2026-12-02

### 10.1 Confirmed project configuration

Read-only inspection of the investigation branch found:

- `Cargo.toml` declares Bevy as `version = "0.15"`, with `bevy_winit`, `bevy_render`, `android-native-activity`, and `android_shared_stdcxx` enabled.
- The Android package metadata sets minimum SDK 26 and target SDK 34.
- The primary Bevy window is configured as `WindowMode::BorderlessFullscreen(MonitorSelection::Primary)` with `resizable: false`.
- The Developer Diagnostics LogPlugin filter includes `wgpu`, `wgpu_core`, `wgpu_hal`, `bevy_render`, and `bevy_winit` at INFO, and the app's own target at DEBUG.
- The diagnostics feature is optional and is not enabled by default.

The Android native activity feature makes the Android lifecycle path relevant to inspect, but the manifest/dependency configuration alone does not prove which lifecycle event occurs during PiP.

### 10.2 Dependency reproducibility limitation

The repository branch does not contain a root `Cargo.lock` file (a fetch for that path returned not found). The CI build log for run `46890851423` reports adding Bevy `0.15.3`, but the available log excerpt does not establish the exact resolved `wgpu`, `winit`, or `android-activity` crate versions.

Therefore:
- Bevy 0.15.3 is confirmed for this CI build.
- Exact transitive dependency versions must not be guessed from the Bevy minor version.
- Before writing version-specific instrumentation or relying on a particular event/API name, capture the resolved dependency graph from the same CI build environment (for example, `cargo tree -i wgpu`, `cargo tree -i winit`, and `cargo tree -i android-activity`) or add an explicitly reviewed dependency-resolution artifact to a future diagnostic workflow.
- Do not introduce a lockfile solely as part of this investigation without a separate dependency-management review.

### 10.3 CI result for supplemental evidence commit

Commit `56ecc14039273fbe3fc8a658dec15d351ad83673` completed workflow run `46890851423` successfully:
- `build-apks`: success
- `validate-cleanup-workflow`: success

This confirms the documentation update did not break the repository's current CI build/validation workflow. It is not device evidence and does not validate a rendering fix.

### 10.4 Diagnostic implementation boundary

The existing Developer Diagnostics build already enables INFO logging for the Bevy/wgpu/winit targets listed above. Before adding more code, first determine which events and surface outcomes those exact resolved crate versions actually expose and whether the current custom tracing layer persists them to the diagnostic log.

A minimal next implementation, if needed, should be observation-only and limited to events available through public Bevy APIs:
- window focus changes;
- window resize and scale-factor changes;
- app lifecycle events exposed by the Android integration;
- timestamped correlation markers.

Do not claim that public Bevy window events expose raw Android `SurfaceCreated`/`SurfaceDestroyed`, Vulkan `vkAcquireNextImageKHR`, `vkQueuePresentKHR`, or swapchain result codes. Those require lower-level instrumentation and may not be accessible through the current app-level API.

### 10.5 Updated conclusion

The source audit confirms the Bevy 0.15 Android NativeActivity configuration and existing developer logging filters. It does not yet reveal a confirmed lifecycle or swapchain defect. The absence of a committed lockfile means the exact transitive wgpu/winit versions need to be captured before version-specific implementation work. Continue with dependency-graph identification and observation-only event correlation; no rendering behavior change is justified at this stage.


## 11. Existing Developer Diagnostics implementation review — 2026-12-02

Read-only inspection of `src/diagnostics.rs` confirms the Developer Diagnostics build already has a file-backed tracing subscriber layer:

- It writes structured tracing events with Unix-millisecond timestamps, level, target, and recorded fields.
- It writes to the app's external files directory under `diagnostics/rustcraft.log` (falling back to the app files directory).
- It truncates the file at app launch and enforces a 1 MiB maximum.
- It is installed through the Developer Diagnostics LogPlugin custom layer; the feature is optional and is not enabled by default.
- Startup messages explicitly state that system-wide Logcat is not accessible to the app.

The current layer is a generic tracing-event recorder. It does not itself subscribe to Bevy window messages, create lifecycle transition markers, query Vulkan surface state, or collect SurfaceFlinger composition data. The existing INFO filters can capture emitted Bevy/wgpu/winit tracing events that pass those filters, but the presence of a target filter does not guarantee that a particular lifecycle or swapchain event is emitted.

### Consequence for next implementation

Do not replace the existing logger or create a second logging pipeline. First add a separate, opt-in observation system only if needed, using Bevy events/messages supported by the resolved Bevy version. It should record:
- app lifecycle transitions if exposed by this Bevy version;
- `WindowFocused`, `WindowResized`, and `WindowScaleFactorChanged` messages where available;
- window dimensions and scale factor at each marker;
- a monotonic timestamp (for event ordering) alongside the existing wall-clock log timestamp.

The logger's 1 MiB cap means repeated event spam could truncate the evidence. Any future instrumentation must be transition-based, bounded, and avoid per-frame INFO logging. Prefer emitting only changes and a small number of correlation markers.

Raw Vulkan acquire/present outcomes and Android SurfaceFlinger state remain outside this generic app-level tracing layer unless a separately reviewed lower-level integration is added.


## 12. Application-level event subscription audit — 2026-12-02

Read-only inspection of `src/lib.rs` found that the current Developer Diagnostics integration:
- installs the custom file-backed LogPlugin layer;
- schedules `diagnostics::startup_diagnostics` in the Startup schedule;
- does not currently register app systems for window focus, resize, scale-factor, or Android app lifecycle observations.

The app's existing gameplay systems are scheduled in Startup/Update, but no overlay-specific lifecycle telemetry is present. This confirms that the current diagnostic log is a sink for tracing events, not a complete window-lifecycle recorder.

A future observation-only system can be added alongside the existing Startup diagnostics without changing rendering behavior, but exact message/event types and reader APIs must be checked against the resolved Bevy version first. The dependency audit is isolated in Draft PR #27 because the previous CI logs did not expose exact transitive versions.

### CI evidence

The documentation/source-audit commit from the prior round completed Run #222 (`46891854515`) successfully:
- `build-apks`: success
- `validate-cleanup-workflow`: success

This confirms the documentation/source review did not break the existing CI workflow. It does not provide device-level overlay evidence.


## 13. Resolved dependency versions and Bevy 0.15.3 event API review — 2026-12-02

### 13.1 Exact Android dependency report

CI Run `46893370545` (Draft PR #27) successfully generated artifact `rustcraft-android-dependency-audit` (artifact ID `15609702064`) for `aarch64-linux-android`:

- Rust `1.100.1`
- Cargo `1.100.1`
- Bevy `0.15.3`
- wgpu `23.0.1`
- winit `0.30.13`
- android-activity `0.6.1`

Both Run #226 jobs passed: `build-apks` and `validate-cleanup-workflow`. No dependency pins or lockfile changes were introduced.

### 13.2 Versioned upstream API verification

Inspected the Bevy `v0.15.3` source:
- `crates/bevy_window/src/event.rs` defines `WindowEvent` as an Event and documents that `EventReader<WindowEvent>` preserves the order events were received from the OS.
- The enum includes `AppLifecycle`, `WindowFocused`, `WindowResized`, `WindowScaleFactorChanged`, `WindowBackendScaleFactorChanged`, `WindowOccluded`, `WindowCreated`, and `WindowDestroyed`.
- `crates/bevy_window/src/lib.rs` registers `WindowEvent` and the related individual event types in `WindowPlugin`.

Versioned sources:
- https://github.com/bevyengine/bevy/blob/v0.15.3/crates/bevy_window/src/event.rs
- https://github.com/bevyengine/bevy/blob/v0.15.3/crates/bevy_window/src/lib.rs

### 13.3 Diagnostic implementation split

A separate Draft PR #28 now contains an observation-only Developer Diagnostics subscriber using `EventReader<bevy::window::WindowEvent>`. It logs only the lifecycle/window transition variants listed above, includes monotonic elapsed milliseconds, and reuses the existing 1 MiB bounded tracing file sink.

This instrumentation does not expose raw Vulkan acquire/present result codes or SurfaceFlinger composition data. It does not alter rendering behavior. PR #28 must pass CI and then be tested on-device before its logs can be treated as evidence.

PR #27 (dependency report) and PR #28 (app-level event observer) remain separate Draft PRs. Neither is merged. No root cause is established.


## 14. Observation-only lifecycle diagnostic build — CI result

Draft PR #28 (`feat/diagnostics/android-window-lifecycle`) passed CI Run #230 (`46894045260`) on head commit `034fd9221532a6db8bf3508d41ec78d67f6642c0`:
- `validate-cleanup-workflow`: success
- `build-apks`: success
- Normal APK build: success
- Developer APK build: success
- APK package/signature verification: success

The Developer APK artifact is `rust-craft-android-apks` (ID `15609712718`). Extracted diagnostic APK:
- `rust-craft-dev-pr28-window-events.apk`
- 16,712,125 bytes
- SHA-256: `27da00d6bcc7af6558a75caa6f7db4fe4851b30adc4db7379ff162fd84fbd2cc`

This is CI build evidence only. No device-level PiP reproduction has yet been performed with this build. The PR remains Draft and unmerged.

## 15. On-device lifecycle log review — 2026-12-02

The user installed and exercised the Developer Diagnostics APK built from PR #28 and supplied the session log, plus a direct observation that YouTube PiP causes green flicker while all touch controls remain responsive; dismissing PiP removes the flicker and controls remain normal.

### 15.1 Confirmed observations

- The log identifies Adreno 640 using the Qualcomm Vulkan driver, build 83a0eede45, dated 2021-11-18.
- The app records AppLifecycle(Running) at monotonic 671 ms and WindowFocused(true) at 1205 ms.
- It later records WindowFocused(false) at 6351 ms and AppLifecycle(Suspended) at 6926 ms.
- It resumes with AppLifecycle(Running) at 42173 ms and WindowFocused(true) at 42314 ms.
- Further focus transitions occur at 66331, 66948, 75017, and 75719 ms; the last focus-loss sequence is followed by AppLifecycle(Suspended) at 75719 ms.
- No WindowResized, WindowScaleFactorChanged, WindowBackendScaleFactorChanged, WindowOccluded, WindowCreated, or WindowDestroyed markers appear in the supplied log.
- The user explicitly reports that game touch/control interaction remains normal during the visible green flicker and after PiP is dismissed.

### 15.2 Interpretation and limits

The log proves that this session included focus loss and app suspension/resumption. It does not establish which exact transition coincided with PiP activation, the green frames, or PiP dismissal because the user did not provide synchronized event timestamps for those actions. The approximately 35.2-second interval between Suspended and Running is consistent with a period in which the app was not actively running, but it cannot be assigned to PiP alone.

The continued responsiveness of touch controls during the reported flicker is useful evidence that the input path remains operational while the visual output is corrupted. It supports investigating the rendering/presentation path separately from touch input; it does not identify whether the failure is in Bevy rendering, wgpu surface handling, Vulkan presentation, the vendor driver, or Android composition.

Startup warnings include unsupported/unrecognized shared present-mode names, EGL fallback messages, a missing downlevel surface-view-format flag, and winit Android lifecycle TODO messages. These are recorded as environment/context, not diagnosed as the cause. The excerpt contains no explicit device-lost, surface-lost, Vulkan acquire/present failure, or fatal renderer error. Absence of such messages is not proof that the lower-level path is healthy.

### 15.3 Updated next investigation

1. Keep PR #28 as an observation-only diagnostic change; its event logger has now produced useful device evidence. Do not merge without explicit approval.
2. Perform one short, synchronized recording/log run with an action timeline: baseline; open PiP; note the first green flicker; tap PiP; tap game; dismiss PiP; note recovery. Record approximate elapsed seconds for each action against the log's monotonic clock.
3. If the issue is reproducible, collect external Android Logcat around the same timestamps (for example, AndroidRuntime, ActivityTaskManager, SurfaceFlinger, and vendor graphics/Vulkan tags) through a developer workstation. The app itself cannot collect system-wide Logcat.
4. Only after synchronized evidence, decide whether a separately isolated lower-level diagnostic is justified. Do not change present mode, window mode, swapchain policy, render-pass clear behavior, shaders, or gameplay as speculative fixes.

### 15.4 Current conclusion

PiP-associated green flicker is confirmed by the user's on-device test; touch controls remain responsive during the symptom and the display returns to normal when PiP is dismissed. The lifecycle log confirms focus and app lifecycle transitions, including one suspension/resumption interval, but cannot yet correlate them precisely with the flicker. Root cause remains unconfirmed.

## 16. PiP on/off immediate-correlation clarification — 2026-12-02

The user has now clarified the repeatable behavior more precisely:

- When YouTube PiP is opened/visible over the game, green flicker begins immediately.
- When YouTube PiP is closed/dismissed, the green flicker stops immediately and the game image returns to normal.
- Touch controls and the game's on-screen interaction remain responsive while the visual corruption is present.
- This is a direct user observation from the latest test, not a conclusion inferred from the lifecycle log.

### 16.1 Reconciliation with the earlier short video

The earlier secondary frame report described one short recording in which the scene appeared restored at later sampled frames while PiP was still visible. The new explicit on/off test reports an immediate and repeatable correlation between PiP visibility and the symptom. Preserve both observations as separate test records; the earlier short clip may have captured a transient interval or a different run and must not override the user's more direct repeatability clarification. A continuous recording spanning PiP open, sustained PiP visibility, and PiP dismissal would resolve this apparent discrepancy.

### 16.2 Updated evidence assessment

PiP visibility is now a strong, repeatable trigger correlated with the green flicker, and PiP dismissal is correlated with immediate recovery. This materially increases confidence that the fault lies in a path activated or altered by PiP presence. It still does not isolate Android composition, Vulkan surface/presentation, the vendor driver, or the game's rendered buffer as the failing component.

The continued touch responsiveness supports treating input and visual presentation as separate paths. It does not establish that gameplay/render scheduling remains entirely unaffected.

### 16.3 Next diagnostic action

Prioritize a continuous, timestamped PiP on/off reproduction over adding speculative renderer changes. If external capture is available, collect Logcat and SurfaceFlinger evidence over the same interval. The existing PR #28 log is useful for lifecycle correlation but has no explicit PiP visibility event and its supplied timestamps were not annotated against the user's actions.

No renderer, shader, window mode, present mode, swapchain, or gameplay change is justified by this clarification alone.


## 17. Bevy/wgpu surface acquisition API audit — 2026-12-02

Versioned upstream source was inspected for Bevy v0.15.3 and wgpu v23.0.1:

- Bevy's RenderApp exposes the public ExtractedWindows resource and schedules prepare_windows in the Render schedule's ManageViews set.
- prepare_windows calls wgpu Surface::get_current_texture for each extracted window. On Outdated it reconfigures the surface and retries acquisition; if the retry fails it emits a warning and continues. Other acquisition errors take the unrecoverable panic path in this Bevy version.
- A successful wgpu SurfaceTexture exposes a public suboptimal boolean. Bevy wraps this texture in its public render-resource SurfaceTexture type, which dereferences to the wgpu type.
- The extracted window also exposes physical dimensions, present mode, surface format, and whether a swapchain texture was acquired.
- This is an API-level observation point after Bevy's acquisition step. It does not expose raw Vulkan acquire/present return codes, Android Surface lifecycle callbacks, or SurfaceFlinger composition details.

### 17.1 Diagnostic extension in PR #28

PR #28 now adds a Developer Diagnostics-only observer in RenderApp, ordered after Bevy's prepare_windows system. It logs only when a snapshot changes and records:
- whether a frame texture is present;
- the successful frame's suboptimal flag, when available;
- physical width and height;
- present mode;
- surface texture format;
- monotonic elapsed milliseconds.

The observer only reads the already-acquired ExtractedWindows state. It does not call get_current_texture, configure_surface, Queue::submit, or present; it does not alter rendering behavior. The existing panic hook remains responsible for preserving panic text from unrecoverable Bevy acquisition failures.

Exact-head CI for commit b261b481a7a4407459c2f8c383048ee58bc208a9 is Run #238 (46898036554), queued at the time of this update. Run #237 (46898016191) covers the immediately preceding commit, not the final head. Do not treat either as passed until the exact-head run completes successfully.

### 17.2 Interpretation limits

A stable successful acquisition snapshot does not rule out a fault later in command submission, GPU execution, presentation, driver handling, or Android composition. A suboptimal transition would be useful correlation evidence but would not by itself prove the cause of green flicker. If no state transition is logged during PiP, that narrows the observable Bevy/wgpu API path but does not clear the lower-level driver/compositor path.

No behavior-changing fix is justified at this stage.


## 18. Live-stream PiP versus recorded-video PiP differential — 2026-12-02

The user has supplied a more discriminating reproduction result:

- YouTube PiP containing an ordinary recorded/clip video does not produce the green visual corruption in the game.
- YouTube PiP containing a live stream does produce the green visual corruption.
- This distinguishes the trigger from PiP visibility alone: PiP with recorded playback is tolerated in this test, while PiP with live playback correlates with the symptom.

### 18.1 Updated interpretation

This result shifts the investigation toward a difference associated with the live playback path or its timing/resource behavior, rather than a generic "any PiP overlay" effect. Candidate areas for evidence collection include live-versus-recorded decoder/output behavior, frame cadence and buffer delivery, and Android composition/presentation interactions under a continuously updating live surface.

These are hypotheses only. The observation does not establish that YouTube uses a particular decoder mode, protected surface, codec, color format, or buffering strategy for the tested live stream. It also does not prove that the game renderer, Vulkan, wgpu, Qualcomm driver, or SurfaceFlinger is the root cause.

### 18.2 Controlled comparison needed

For a useful A/B record, keep the game scene, device orientation, PiP position/size, network conditions, and approximate test duration constant. Compare:
1. game with no PiP;
2. PiP playing a recorded clip;
3. PiP playing a live stream;
4. dismiss live PiP and confirm recovery.

Record the approximate time of each action and, where possible, keep one continuous screen recording and Developer Diagnostics log for the full sequence. If practical, repeat the comparison with a second live stream and a second recorded clip to avoid attributing a one-off stream/codec issue to all live playback.

### 18.3 Diagnostic priority and limits

Correlate the A/B actions with PR #28's transition-only surface snapshots. A surface-state change that occurs only during live PiP would be useful evidence, not proof of causation. If the snapshots remain stable, the failure may still occur later in GPU execution/presentation, vendor driver handling, or Android composition, which this Bevy/wgpu observer cannot inspect.

Do not change input handling, gameplay, shaders, renderer configuration, present mode, window mode, or swapchain policy based on this result alone. Keep PRs #26 and #28 Draft and unmerged pending evidence.
