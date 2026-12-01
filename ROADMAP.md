# Rust Craft Mobile — Roadmap & Project Status

Last updated: 2026-12-01 (UTC) — diagnostics hardening CI verified

## Project goal

Build a Minecraft-like voxel sandbox for Android in Rust, developed from Termux on Android with GitHub Actions producing ARM64 APKs. Package ID: `com.ustzyix.rustcraft`.

## Current verified status

### Phase 1 — CI/CD and Base APK
**Status: IN PROGRESS — NOT COMPLETE**

- [x] Repository and initial Rust/Bevy project scaffold exist on `main`.
- [x] Android APK workflow exists.
- [x] Initial Bevy 3D smoke-test scene exists (camera, point light, green cube).
- [x] Initial failure diagnosed: configured Android assets directory (`assets/`) was absent; fixed by adding `assets/.gitkeep` on the PR branch.
- [x] Follow-up Run `46633289490` inspected: Rust/Bevy release compilation succeeded, but APK packaging failed because cargo-apk had no Release signing keystore configured; artifact verification/upload were skipped.
- [x] CI-only signing fix prepared on `fix/phase-1-apk-build`: generate a short-lived test keystore at runtime (not committed, not a production/store key), then verify package ID, ARM64 native library, and APK signature before upload.
- [x] Fix prepared on branch `fix/phase-1-apk-build`: add `assets/.gitkeep`, enable pull-request and manual workflow triggers, verify the assets directory and APK output, and fail artifact upload when no APK exists.
- [x] Draft PR opened: [#1 — fix(android): restore Phase 1 APK build](https://github.com/ustzyix/rust-craft-mobile/pull/1).
- [x] PR branch workflow Run `46634660569` completed successfully.
- [x] APK artifact inspected for package ID `com.ustzyix.rustcraft`, ARM64 ABI/native libraries, manifest, and signature.
- [x] User reports the APK installs and launches on an Android device without immediately closing.
- [ ] Confirm the physical-device scene matches the expected green-cube smoke test. User reports a stationary purple 3D-looking cuboid instead; this is an unresolved visual discrepancy.
- [ ] Obtain device-side graphics/runtime evidence (Android model/GPU and relevant logcat output) to determine whether the render loop continues and whether graphics/shader warnings occur.

**Completion rule:** Phase 1 is complete only after a successful APK build, artifact validation, and real-device launch/smoke-test evidence showing the expected scene. A successful CI build or app launch alone is insufficient.

## Planned phases

### Phase 2 — Voxel engine and touch controls
**Status: NOT STARTED — blocked on Phase 1 completion**

- [ ] Implement 16×16×16 chunk data.
- [ ] Implement face culling and greedy meshing; do not spawn one Cuboid entity per world block.
- [ ] Implement AABB-based player movement and collision, including jumping.
- [ ] Implement mobile controls: left-side movement joystick, right-side swipe camera control, and tap interactions for mining/placing.
- [ ] Keep world/game logic in the server-side module and rendering/input in the client-side module.

### Phase 3 — Bedrock asset loader
**Status: NOT STARTED**

- [ ] Inspect Android PackageManager for the installed Minecraft package and its base/split APK paths.
- [ ] Stream eligible assets from APK/split archives into memory; do not extract copyrighted game assets to the repository or bundle them.
- [ ] Build the texture atlas at runtime.
- [ ] Provide procedural/checker fallback textures when Minecraft is not installed.

### Phase 4 — Mod and mcpack support
**Status: NOT STARTED**

- [ ] Support `.mcpack` and `.zip` data packs from the app's external mods directory.
- [ ] Support data-driven JSON/RON definitions.
- [ ] Evaluate a sandboxed interpreter such as Rhai or Wasmi for scripts; avoid JIT assumptions on Android.

### Phase 5 — UDP multiplayer
**Status: NOT STARTED**

- [ ] Preserve the decoupled server/client architecture.
- [ ] Evaluate UDP networking with Lightyear or bevy_renet.
- [ ] Add synchronization and multiplayer tests after single-player foundations are stable.

## Architecture constraints

- Bevy 0.15 with `default-features = false`; Android target `aarch64-linux-android`.
- Chunk-based voxel rendering with face culling and greedy meshing.
- ServerPlugin owns world state, terrain generation, AABB physics, and mining/placing rules.
- ClientPlugin owns rendering, camera, audio, and touch UI.
- Single-player runs the server in-process to preserve a future multiplayer boundary.
- Never commit Mojang copyrighted assets to GitHub.
- Keep Android mod files under `Android/data/com.ustzyix.rustcraft/files/mods/`.

## Change and release policy

- Work on isolated branches and use Draft PRs for application-code changes unless a separately approved direct-main change is explicitly requested.
- Roadmap/status updates are committed directly to `main` so the project always reflects the latest verified state.
- Do not treat planned, unverified, or failed work as complete.
- Do not start Phase 2 until Phase 1 completion evidence is recorded.

## Phase 1 Evidence — CI APK Build

- [x] GitHub Actions Run `46634660569` completed successfully on commit `792efb024c77d9eb7e41a6c2b44893cbc5534036`.
- [x] Release APK build completed; CI generated an ephemeral signing keystore for this smoke-test build only.
- [x] CI verified package ID `com.ustzyix.rustcraft`, native libraries under `lib/arm64-v8a/`, and APK signature (v2 and v3).
- [x] Artifact `rust-craft-apk` uploaded: Artifact ID `15480423773`, 31,725,938 bytes, SHA-256 `27019d00e5fc943a81e3278b6fd83cea6d9d4ac11757c0056ab54e623f6895a`.
- [x] Downloaded artifact ZIP inspected: contains aligned `rust-craft.apk` (15,995,325 bytes) and `rust-craft-unaligned.apk` (15,985,269 bytes); aligned APK includes `lib/arm64-v8a/librust_craft_mobile.so` and `lib/arm64-v8a/libc++_shared.so`.
- [x] User reports APK installs and launches without immediately closing.
- [ ] Physical-device visual smoke test: expected green cube not yet confirmed; user reports a purple cuboid.
- [ ] Device-side log evidence for graphics backend, shader/material warnings, and render-loop/lifecycle behavior.

## Phase 1 Source Review — Commit 792efb0

Read-only review of `src/lib.rs` and `Cargo.toml` at the exact APK build commit:

- [x] `src/lib.rs` creates a `Cuboid::new(1.0, 1.0, 1.0)` mesh.
- [x] Material is assigned with `Color::srgb(0.25, 0.65, 0.25)` — a green RGB value, not magenta/purple.
- [x] A `PointLight` and `Camera3d` are spawned in the Startup system.
- [x] No object-rotation or touch-input system is registered in this smoke-test scaffold; a stationary object and no touch response are expected at this stage.
- [x] Run `46634660569` artifact metadata identifies head branch `fix/phase-1-apk-build` and exact head SHA `792efb024c77d9eb7e41a6c2b44893cbc5534036`.
- [ ] Root cause of the purple appearance is unknown. The source color being green narrows the investigation but does not prove a GPU/driver or shader fault.
- [ ] Obtain device-side logs and device/GPU details before changing rendering code.

**Current decision:** Keep PR #1 unmerged, do not modify application code on `main`, and do not start Phase 2 until the purple-render discrepancy is explained and the green-cube smoke test is verified.


## Developer Diagnostics APK — Draft PR #2

**Status: CI VERIFIED — DEVICE RETEST PENDING**

- [x] Created isolated branch `feat/developer-diagnostics-apk` based on `fix/phase-1-apk-build`.
- [x] Added compile-time `developer-diagnostics` feature; the Normal build leaves the file-backed diagnostics layer out.
- [x] Added a Bevy tracing layer for application / Bevy / wgpu events and a Rust panic hook where the process permits unwinding.
- [x] Enforced a hard 1 MiB log-file limit during writes, including panic-hook output; logging stops when the limit is reached.
- [x] Each Developer APK launch creates a fresh log and records session start time and configured byte limit.
- [x] Changed default tracing verbosity to INFO, retained app-target DEBUG, and restricted Naga / Naga Oil to WARN and above to reduce shader-compiler noise.
- [x] Updated diagnostics documentation to match the enforced per-launch limit and filtering behavior.
- [x] Configured the Developer build package ID as `com.ustzyix.rustcraft.dev`; Normal remains `com.ustzyix.rustcraft`.
- [x] Updated CI to build both APK variants and verify package IDs, ARM64 native libraries, and signatures.
- [x] Documented the app-specific diagnostics log path: `Android/data/com.ustzyix.rustcraft.dev/files/diagnostics/rustcraft.log`.
- [x] Earlier dual-APK build Run `46643143833` passed on commit `bc47b5f19e8a93b193e75021e790ece15b571ded`.
- [x] Diagnostics hardening commit: `749332c91f147e4c69e18db2dd76af9c63b5a1fc`.
- [x] GitHub Actions Run `46647875504` completed successfully on the hardened commit. Normal APK build, Developer APK build, dual package-ID / ARM64 native-library / APK-signature verification, and artifact upload all passed.
- [x] CI uploaded the updated `rust-craft-android-apks` artifact, Artifact ID `15487804998`, size 31,752,949 bytes, expires 2027-03-01. [Download updated artifact](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46647875504/artifacts/15487804998).
- [x] Reviewed the first device-generated log excerpt: Naga DEBUG output was excessively verbose; two Vulkan present-mode WARN messages and a winit content-rect TODO were present; no panic, shader compilation failure, pipeline validation failure, device-lost, surface-lost, or fatal event appeared in the excerpt. This is not proof that the full session was error-free.
- [ ] Install and launch the updated Developer APK from Run `46647875504` on the Xiaomi Android 13 / Adreno device.
- [ ] Verify the new log is created, starts fresh per launch, remains at or below 1 MiB, and is readable from the device's file manager.
- [ ] Confirm Naga DEBUG noise is reduced and relevant renderer / adapter / shader warnings and errors remain visible.
- [ ] Reproduce the purple-cube issue and inspect the updated log for a specific rendering failure.

Draft PR: [#2 — feat(android): add separate developer diagnostics APK](https://github.com/ustzyix/rust-craft-mobile/pull/2).

**Limitations:** This is in-process tracing capture, not unrestricted system Logcat access. It cannot read other apps' logs or guarantee capture after native aborts, GPU driver resets, or force-stops. PR #2 is application-code work and remains unmerged. PR #1 also remains unmerged. Phase 1 remains IN PROGRESS and Phase 2 remains blocked.
