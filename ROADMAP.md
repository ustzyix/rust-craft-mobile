# Rust Craft Mobile — Roadmap & Project Status

Last updated: 2026-12-02 (UTC) — PR #11 and PR #13 merged; Phase 3B manifest validator integrated; Phase 3C design gate documented

## Project goal

Build a Minecraft-like voxel sandbox for Android in Rust, developed from Termux on Android with GitHub Actions producing ARM64 APKs. Package ID: `com.ustzyix.rustcraft`.

## Current verified status

### Phase 1 — CI/CD and Base APK
**Status: COMPLETE — BUILD, DEVICE RENDERING, AND TOUCH SMOKE TEST VERIFIED**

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
- [x] Physical-device green-cube smoke test confirmed by user after enabling Bevy `tonemapping_luts` on the PR #2 branch.
- [x] Device-side diagnostics identify Adreno 640 with Vulkan; reviewed logs show no panic, shader compilation failure, pipeline validation failure, GPU device lost, or surface lost in the supplied excerpts.
- [x] User verified all four touch-drag directions on the corrected Developer APK: left drag rotates left, right drag rotates right, upward drag rotates upward, and downward drag rotates downward.

**Completion rule:** Phase 1 is complete after a successful APK build, artifact validation, and real-device launch/smoke-test evidence showing the expected green cube and verified touch-drag interaction. All conditions are now met.

## Planned phases

### Phase 2 — Voxel engine and touch controls
**Status: PLAYER + MOBILE CONTROLS MERGED; mining/placing interactions remain**

- [x] Implement initial 16×16×16 chunk data model; host tests and Android device regression pass. PR #3 merged to `main` as `fe62936736c1182cdd43d52e58e3598c9fca576e`.
- [x] Implement deterministic CPU-side face culling and greedy chunk meshing; do not spawn one Cuboid entity per world block. PR #5 merged as `4d442d06390b09c46b8029d8272fe6eab68a2344`; CI Run `46674023675` passed 20/20 tests and both APK builds; physical-device regression passed.
- [x] Complete integrated Player milestone: PR #11 merged to main as 85df5572690b3ee001d392ff0887df6c5d064897. Exact-head CI Run 46712753046 passed 40/40 Rust tests, Normal and Developer ARM64 APK builds, and APK signature v2/v3 verification. Final Developer APK artifact 15523437857 from Run 46713120785 passed user device smoke test on 2026-12-02. Mobile joystick, camera look, jump, touch ownership, and client/server boundary are integrated. PlayerInput remains an in-process single-player bridge, not a network protocol.
- [x] Add renderer-independent AABB collision / kinematic physics core (swept axis resolution, directional collision flags, gravity, grounded jump gating, landing); PR #10 merged as `27036b1245cc273c1ca4b19b24ef6aacf7e7c6c1`. Pre-merge CI Run `46683874687` passed 32/32 Rust tests and both APK builds; user verified Developer APK regression 6/6; post-merge CI Run `46688746617` passed on the exact merge commit and uploaded artifact `15510532270` (SHA-256 `9f44809aa0732d91bedfa18b4a6e44fd676eef1a0847a56e3f847a191c0d4e94`). Physics core is integrated with the visible Player in merged PR #11.
- [x] Implement mobile movement/look/jump controls in merged PR #11: left-side virtual joystick, right-side camera swipe, and separate Jump touch zone. User device regression passed on 2026-12-02. The latest-APK smoke test passed on 2026-12-02; this is merged and passed user device testing.
- [ ] Implement tap interactions for mining and placing blocks.
- [x] Connect CPU-side `ChunkMesh` output to Bevy render assets/entities and display generated terrain; PR #9 merged as `561961cc908616b34652d4b7f558aad9fc6303e6`, with 23/23 pre-merge tests and physical-device validation passed.
- [x] Keep world/game logic in the server-side module and rendering/input in the client-side module for the current initial renderer.

### Phase 3 — Resource Loader and Texture Atlas
**Status: PHASE 3B COMPLETE; PHASE 3C CPU RESOURCE PIPELINE MERGED; GPU RUNTIME INTEGRATION PENDING**

- [x] Record platform-neutral loader, validation, atlas, fallback, and device-test architecture in PHASE_3_RESOURCE_PIPELINE_PLAN.md.
- [x] Merge bounded in-memory ZIP/manifest validation, canonical PNG decode/resource-pack image loading, and deterministic CPU atlas packing in PR #21; merge commit `e5e3d9d0ba4b9c1cdf6aa4d3771970505ee881f8`.
- [x] Post-merge Main CI Run `46794867164` passed on the exact merge commit: Rust unit tests, Normal and Developer ARM64 APK builds, APK verification, and artifact upload. Artifact ID `15563312321`, 33,097,335 bytes, SHA-256 `0d2b91791ecc06a34f9321b7019c6f86e20e66cf23887e05125213cecbcfbfea`.
- [ ] Prove Android package visibility and permitted base/split APK resource access on the target Android 13 device; this is an optional capability proof, not a prerequisite for the independent fallback pipeline.
- [x] Implement the platform-neutral resource ID parser and bounded manifest validator in `src/resources.rs`; PR #13 merged to `main` as `d9831e85545bfa52263fb1bb041e0f2c5289317e`. Exact-head CI Run `46715852602` passed and the user confirmed the Developer APK operates normally on-device.
- [x] Phase 3C CPU implementation: bounded PNG decoder (4 MiB input, 512×512, 1 MiB decoded/image, 16 MiB aggregate), ZIP/manifest validation (32 MiB archive, 2,048 entries, 8 MiB/entry, 64 MiB aggregate uncompressed), and deterministic CPU atlas (512 textures, 1024×2048, 2-pixel extruded gutters, bounded allocation) with tile-repeat UV reference.
- [ ] Phase 3C GPU strategy: texture-array versus custom atlas shader, shader validation, six-face mapping, greedy-quad repetition and filtering/bleed checks on target Adreno/Vulkan device.
- [ ] Phase 3C device validation: test original synthetic fixtures and user-owned resource packs on the target Android device; record memory and frame-time evidence.
- [ ] Phase 3D: integrate client-owned GPU resources and original fallback textures only after the UV/texture strategy is proven.
- [ ] Phase 3E: validate no-source fallback, malformed/missing source handling, greedy tile repetition, and Android device behavior.

- [x] Reviewed LeviLauncher-Android at upstream commit `971b6aa32c05fb4dfbad6e8c3971e7ef10b56973`; findings, source paths, license notes, adoption map, and Android 13 proof plan are in [LEVI_LAUNCHER_RESEARCH.md](LEVI_LAUNCHER_RESEARCH.md).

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
- [x] Physical-device visual smoke test: user confirms the cube is now green after the `tonemapping_luts` feature was enabled.
- [x] Device-side log evidence identifies Adreno 640 / Vulkan; supplied excerpts contain no fatal renderer or GPU-loss errors.
- [x] Physical-device touch-drag direction test passed on the corrected Developer APK: left/right/up/down drags all rotate in the matching direction.

## Phase 1 Source Review — Commit 792efb0

Read-only review of `src/lib.rs` and `Cargo.toml` at the exact APK build commit:

- [x] `src/lib.rs` creates a `Cuboid::new(1.0, 1.0, 1.0)` mesh.
- [x] Material is assigned with `Color::srgb(0.25, 0.65, 0.25)` — a green RGB value, not magenta/purple.
- [x] A `PointLight` and `Camera3d` are spawned in the Startup system.
- [x] No object-rotation or touch-input system is registered in this smoke-test scaffold; a stationary object and no touch response are expected at this stage.
- [x] Run `46634660569` artifact metadata identifies head branch `fix/phase-1-apk-build` and exact head SHA `792efb024c77d9eb7e41a6c2b44893cbc5534036`.
- [x] Root cause of purple appearance identified: Bevy's default TonyMcMapFace tonemapping requires the `tonemapping_luts` feature, which was missing from `Cargo.toml`.
- [x] Added `tonemapping_luts` on PR #2 branch; CI Run `46649264626` succeeded and user confirmed green cube on device.

**Current decision (2026-12-01):** PR #1 was merged to `main` as `276670e0474f5f191c52d25319b334b27e3947f8`. The post-merge `main` APK workflow passed in Run `46653532491` on that exact merge commit; artifact `rust-craft-apk` (ID `15492197029`) was uploaded and is unexpired. PR #2 was merged to `main` as `c6f6718278497ca760522ecf5f9321ed0d4d7b3c` after explicit approval; post-merge APK CI passed on the merge commit (Run `46655355220`). Green-cube rendering and all four touch-drag directions were verified by the user on a physical Android device. Phase 1 acceptance criteria are met; Phase 2 is unblocked. Application-code changes remain on isolated branches / Draft PRs until explicitly approved.


## Developer Diagnostics APK — Draft PR #2

**Status: CI VERIFIED — DEVICE LOGGING VERIFIED — TOUCH INPUT VERIFIED**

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
- [x] User installed and launched the Developer APK and supplied its app-generated diagnostics log from the Xiaomi Android 13 / Adreno device.
- [x] Verified the log header identifies the app-specific diagnostics path and configured 1 MiB cap; the supplied excerpt contains Bevy / wgpu / Vulkan startup diagnostics.
- [x] Reviewed the hardened logging output: Naga DEBUG noise is reduced; Vulkan present-mode warnings and winit lifecycle messages remain visible.
- [x] User confirmed the green cube renders correctly after enabling `tonemapping_luts`.

PR: [#2 — feat(android): diagnostics and interactive Phase 1 smoke test](https://github.com/ustzyix/rust-craft-mobile/pull/2). Its tested head was `632cf21e160ef995e3aecc9b79ca3bd86cda594c`; CI Run `46651957055` passed, and the user verified all four touch directions on-device. PR #2 was merged after explicit approval as `c6f6718278497ca760522ecf5f9321ed0d4d7b3c`; post-merge Run `46655355220` passed.

**Limitations:** This is in-process tracing capture, not unrestricted system Logcat access. It cannot read other apps' logs or guarantee capture after native aborts, GPU driver resets, or force-stops.

## Touchscreen Smoke-Test Interaction — Draft PR #2

**Status: IMPLEMENTED — CI VERIFIED — ALL FOUR DEVICE DIRECTIONS VERIFIED**

- [x] Added a DemoCube marker component and registered an Update system using Bevy's Touches resource.
- [x] Implemented one-finger drag rotation: horizontal delta rotates around world Y; vertical delta rotates around local X.
- [x] Initial implementation commit: 0f6b2224a0b0b3a2f7e60dd0ba16443f1b038694.
- [x] User's first interaction report confirmed touch input was received, but both horizontal and vertical rotation directions felt inverted.
- [x] Corrected the signs applied to both touch-delta axes in commit 632cf21e160ef995e3aecc9b79ca3bd86cda594c; no other gameplay or rendering systems changed.
- [x] GitHub Actions Run 46651957055 completed successfully on the corrected commit. Both Normal and Developer APK builds, package-ID / ARM64 native-library / APK-signature checks, and artifact upload passed.
- [x] Artifact rust-craft-android-apks, Artifact ID 15490154207, uploaded successfully. https://github.com/ustzyix/rust-craft-mobile/actions/runs/46651957055
- [x] User verified on the corrected Developer APK: left drag → left rotation; right drag → right rotation; upward drag → upward rotation; downward drag → downward rotation.
- [x] User's four-way device test confirms the corrected direction mapping. Current device log does not record touch coordinates or rotation deltas, so direction correctness is established by the user's direct interaction test rather than log telemetry.

Diagnostic note: The latest supplied device log confirms startup on Adreno 640 / Vulkan and contains no observed panic, shader compilation error, pipeline validation error, device-lost, or surface-lost event. It does not contain touch-delta telemetry, so it cannot prove the direction correction itself.

## Post-merge Main CI — PR #1

- [x] PR #1 merged successfully; merge commit: `276670e0474f5f191c52d25319b334b27e3947f8`.
- [x] Main push workflow Run `46653532491` completed with conclusion `success` on the exact merge commit.
- [x] Release APK build, output verification, package / ABI / signature verification, and artifact upload all passed.
- [x] Main artifact `rust-craft-apk`, Artifact ID `15492197029`, 31,725,843 bytes; expires 2027-03-01.
- [x] PR #2 diagnostics and touch-interaction application changes are merged to `main` in commit `c6f6718278497ca760522ecf5f9321ed0d4d7b3c`.


## Merge workflow and proactive notification

- [x] Added [`MERGE_POLICY.md`](MERGE_POLICY.md) on 2026-12-01.
- [x] The assistant must proactively notify the user whenever a PR reaches merge readiness, before taking any merge action.
- [x] Each notice must include the PR identity, exact tested head SHA, CI/test evidence, mergeability, scope, risks, and a clear recommendation.
- [x] A readiness notice is not permission to merge. Explicit approval for that specific PR is still required.
- [x] After merge, verify the merge commit and post-merge main CI before treating the integration as stable.
- [x] PR #2 merged as `c6f6718278497ca760522ecf5f9321ed0d4d7b3c`; its pre-merge CI passed on head `632cf21e160ef995e3aecc9b79ca3bd86cda594c` in Run `46651957055`.
- [x] PR #3 merged after explicit approval; merge commit `fe62936736c1182cdd43d52e58e3598c9fca576e` is confirmed as the current `main` head.
- [x] Post-merge CI Run `46660691517` completed successfully on merge commit `fe62936736c1182cdd43d52e58e3598c9fca576e`; host unit tests, Normal/Developer APK builds, APK verification, and artifact upload all passed.
- [x] Follow-up `main` documentation push Run `46660838741` completed successfully on `eb0c476473371878b174652890710c59c176a8e0`.


## Phase 2 — Initial implementation progress

- [x] Phase 2 started on isolated branch `feat/phase-2-voxel-foundation`; no application code was committed directly to `main`.
- [x] Opened Draft [PR #3 — server-owned voxel chunk data foundation](https://github.com/ustzyix/rust-craft-mobile/pull/3).
- [x] Added `VoxelChunk` with 16×16×16 (`4096`) block storage and stable `BlockId` values; no per-block Bevy entities.
- [x] Added world/chunk/local coordinate types; negative world coordinates use Euclidean division/remainder.
- [x] Added server-owned `VoxelWorld` Bevy resource and initialized it from `ServerPlugin`.
- [x] Added five Rust unit tests for dimensions/indexing, positive and negative chunk boundaries, AIR defaults, change revisions, and world storage.
- [x] Added `cargo test --lib` to the PR workflow so the unit tests are actually executed in CI.
- [x] CI Run `46658851031` completed successfully for PR #3 head `2e96949cffd0e0937bdb137ea8e2d750086af7fa` (PR merge-ref checkout `e42d5dc17df41416ae8cc50de8a4ff9d4cdf084d`): Rust unit tests 5/5 passed; Normal and Developer APK builds, APK verification, and artifact upload all passed.
- [x] Linux host-test dependencies isolated to the test invocation: CI installs `libasound2-dev` and runs `cargo test --lib --features host-tests`; `host-tests` enables `bevy/x11` only for host tests, not the Android APK build invocations.
- [x] CI artifact `rust-craft-android-apks`, ID `15493328065`, size 32,962,291 bytes, SHA-256 `7eb472224b52c369cf190839a37667015da56e644c0c9328d030bfb7b301efce`, expires 2027-03-01. [Run and artifact](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46658851031).
- [x] User installed the Developer APK from Artifact `15493328065` and confirmed normal launch, green block rendering, and unchanged touch interaction on the target Android device.
- [x] PR #3 exact head `2e96949cffd0e0937bdb137ea8e2d750086af7fa` has a successful CI check (Run `46658851031`, Job `142682573397`), 5/5 host unit tests, verified Normal/Developer APKs, and device regression evidence.
- [x] PR #3 is marked Ready for review; GitHub reports `mergeable=true` and `mergeable_state=clean`. Scope: 4 files, +229/-2; no production or copyrighted assets.
- [x] User explicitly approved PR #3; merged to `main` as `fe62936736c1182cdd43d52e58e3598c9fca576e`.
- [x] Post-merge `main` CI Run `46660691517` completed successfully on merge commit `fe62936736c1182cdd43d52e58e3598c9fca576e`.
- [x] Deterministic terrain generation merged in PR #4; post-merge main CI passed on exact merge commit.
- [ ] Next: implement visible-face extraction and greedy meshing, with mesh correctness tests before rendering integration.
- [ ] Next: add AABB collision/movement and touch controls after the world and mesh layers stabilize.


## Phase 2 — Terrain Generation Work

- [x] Created isolated branch `feat/phase-2-terrain-generation` from current `main`.
- [x] Opened Draft [PR #4 — deterministic voxel terrain generation](https://github.com/ustzyix/rust-craft-mobile/pull/4).
- [x] Added seeded Perlin height-map terrain with configurable base height, amplitude, frequency, and dirt depth.
- [x] Added complete 16×16×16 chunk generation using grass, dirt, stone, and AIR; generation is data-only and does not create per-block entities or alter the current green-cube scene.
- [x] Registered `TerrainGenerator` as a server-owned Bevy resource.
- [x] Added six unit tests covering deterministic output, seed variation, material layers, chunk contents, empty upper chunks, and negative chunk coordinates.
- [x] CI Run `46661996516` completed successfully for PR #4 head `de72f39e0a121f75f900762332b7ee6abd4d5f4b` (PR merge-ref checkout `7ecb05572b6420cfea11ef5ca914698169f852a6`).
- [x] Host tests passed: 11/11 total (6 terrain + 5 voxel), Failed 0, Ignored 0.
- [x] Normal and Developer Android APKs built; package IDs `com.ustzyix.rustcraft` and `com.ustzyix.rustcraft.dev`, ARM64 libraries, alignment, and v2/v3 signatures verified.
- [x] Artifact `rust-craft-android-apks`, ID `15495016359`, size 32,963,709 bytes, SHA-256 `2b2d651bc0e59140ef07b8de7a3ff18d534ab53537bd1735365787a27b7be1f3`, expires 2027-03-01. [Run and artifact](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46661996516).
- [x] User installed and tested the Developer APK from the PR #4 CI artifact on the target Android device; app launch, green-cube rendering, all four touch directions, and no-freeze/no-force-close regression passed.
- [x] Supplied device diagnostics confirm Adreno 640 / Vulkan startup and successful Bevy diagnostics initialization; no panic, shader/pipeline validation error, GPU device lost, or surface lost appears in the supplied log. EGL/Vulkan capability and winit lifecycle warnings remain non-fatal in this test.


### PR #4 CI evidence review — 2026-12-01

- [x] Workflow Run `46661996516`, Job `142693774047`, completed with conclusion `success`.
- [x] Run's reported PR head SHA: `de72f39e0a121f75f900762332b7ee6abd4d5f4b`; job checked out synthetic PR merge commit `7ecb05572b6420cfea11ef5ca914698169f852a6`.
- [x] `cargo test --lib --features host-tests`: 11 passed, 0 failed, 0 ignored. This includes all 6 terrain tests and all 5 voxel foundation tests.
- [x] Normal APK and Developer APK compiled and passed alignment, package ID, ARM64 library, and APK v2/v3 signature verification.
- [x] Artifact `rust-craft-android-apks` ID `15495016359`; 32,963,709 bytes; SHA-256 `2b2d651bc0e59140ef07b8de7a3ff18d534ab53537bd1735365787a27b7be1f3`.
- [x] Physical-device regression passed: user confirmed app opens normally, green cube remains visible, all four touch directions behave correctly, and no freeze or force-close occurred.
- [x] The diagnostics log shows Android start/stop/resume/destroy lifecycle notifications; these do not indicate a crash in the supplied excerpt.
- [x] PR #4 reviewed for readiness: GitHub reports `mergeable=true` and `mergeable_state=clean`; exact head remains `de72f39e0a121f75f900762332b7ee6abd4d5f4b`; scope is 2 files (+226/-3), application code only.
- [ ] Terrain is data-only and is not yet connected to a renderer; the device regression proves no regression to the existing scene, not visible terrain output.
- [x] User explicitly approved PR #4; it was merged as `fa72a13939959563716883e61f3a066d1f6539b1`.
- Note: CI emitted non-fatal Cargo warnings for currently unused `serde_json` and `zip` dependencies; builds and verification still succeeded.


### PR #4 physical-device regression and readiness — 2026-12-01

- [x] User reports all four regression checks passed on the target Android device: app opens, green cube is visible, touch directions remain correct, and no freeze/force-close occurs.
- [x] Diagnostics session started at Unix ms `1796133728319`; adapter is `Adreno (TM) 640`, backend Vulkan; Developer diagnostics logger initialized successfully.
- [x] No panic, shader compilation failure, pipeline validation failure, GPU device lost, or surface lost is present in the supplied log excerpt.
- [x] Non-fatal warnings remain: EGL platform/presentation warnings, missing `SURFACE_VIEW_FORMATS` downlevel flag, unrecognized shared present modes, and winit Android lifecycle TODO/native-window timing message. These did not prevent the reported device test from passing.
- [x] PR #4 exact head `de72f39e0a121f75f900762332b7ee6abd4d5f4b`; CI Run `46661996516` / Job `142693774047` passed; 11/11 host tests; both APK variants verified; artifact ID `15495016359`.
- [x] GitHub pull request state refreshed: `mergeable=true`, `mergeable_state=clean`; main ref at review time `a8974b59e3afb0b53f97339ed736ee7e04190a15`.
- [x] Explicit user approval was received and PR #4 merged as `fa72a13939959563716883e61f3a066d1f6539b1`. Terrain visualization remains future work.


### PR #4 merge record — 2026-12-01

- [x] User explicitly approved merging PR #4; merged successfully with merge commit `fa72a13939959563716883e61f3a066d1f6539b1`.
- [x] GitHub confirms PR #4 is closed and merged; source head was `de72f39e0a121f75f900762332b7ee6abd4d5f4b`.
- [x] Post-merge Build Android APKs workflow triggered on `main`: Run `46663437371` (run #44), exact merge SHA `fa72a13939959563716883e61f3a066d1f6539b1`.
- [x] Post-merge Run `46663437371` (run #44), Job `142698851222`, completed with `success` on exact merge SHA `fa72a13939959563716883e61f3a066d1f6539b1`.
- [x] Post-merge job completed all 16 steps successfully: host Rust tests, Normal APK, Developer APK, APK verification, and artifact upload.
- [x] Artifact `rust-craft-android-apks`, ID `15495502984`, size 32,963,829 bytes, SHA-256 `ca6dd39d2db25567aea60cffed7a36b2cbd2a746371faee7423caf660e31d266`, expires 2027-03-01. [Run and artifact](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46663437371).
- [ ] Terrain remains data-only; renderer integration / visible terrain and mesh generation are future tasks.


## Branch cleanup — 2026-12-01

- [x] Post-merge Build Android APKs Run `46671246354` completed successfully on exact PR #8 merge commit `8dd9c5bb3049b4e056977c5133ec4153f844d783`.
- [x] Safe Branch Cleanup Preview Run `46671734723` / Job `142728502942` succeeded. It identified seven eligible merged historical branches and preserved `feat/phase-2-chunk-mesh-generation` because PR #5 remains open.
- [x] After explicit user approval, Confirm Run `46672459696` / Job `142731115526` succeeded and deleted all seven eligible branches.
- [x] Verified remote branch inventory after cleanup: `main` and `feat/phase-2-chunk-mesh-generation` only.
- [x] No PRs, commits on `main`, workflow runs, or build artifacts were deleted; these remain the historical audit trail.
- [ ] Follow-up safety hardening: repeat merged-PR identity, compare-to-main, and exact-merge-SHA successful CI checks at deletion time.

**Current branch status:** `main` is the stable integration branch. `feat/phase-2-chunk-mesh-generation` remains the only active feature branch for open Draft PR #5. No further branch deletion is pending.


## Phase 2 — Greedy Chunk Meshing / PR #5 merge record

- [x] PR #5 marked Ready for review after merge-readiness checks and explicit user approval.
- [x] PR #5 merged successfully into `main` using squash merge.
- [x] PR: https://github.com/ustzyix/rust-craft-mobile/pull/5
- [x] Source branch: `feat/phase-2-chunk-mesh-generation`; exact tested head SHA: `d1f79df9ebc2a16ae76738b2ebd586592282241d`.
- [x] Merge commit / current `main` head at merge: `4d442d06390b09c46b8029d8272fe6eab68a2344`.
- [x] CI Run `46674023675`, Job `142736752653`: success on exact PR head; 20 Rust unit tests passed, 0 failed; Normal and Developer APKs built and verified.
- [x] APK artifact `rust-craft-android-apks`, ID `15502366929`, 32,962,658 bytes, SHA-256 `f99f95e9a7be81dc93f567ebdbeebfefb79a29143df753e771451f94f1c0cba4`.
- [x] User confirmed physical-device regression: app opens normally, Green Cube visible, four touch directions correct, no freeze or force-close.
- [x] PR scope: `src/mesh.rs` plus module export in `src/lib.rs`; CPU-side mesh descriptions only, no Bevy render integration, no production/copyrighted assets.
- [x] Post-merge main CI Run `46676019626`, Job `142743954954`, completed with `success` on exact merge SHA `4d442d06390b09c46b8029d8272fe6eab68a2344`.
- [x] All 16 job steps passed, including `cargo test --lib --features host-tests`, Normal APK build, Developer APK build, APK verification, and artifact upload.
- [x] Post-merge artifact `rust-craft-android-apks`, ID `15503740812`, size 32,962,741 bytes, SHA-256 `9b4c3d07ee896f47d85a0077f9379409a560c8234e26620c558af91a3dd62789`, expires 2027-03-01. [Run and artifact](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46676019626).
- [x] PR #5 is closed and merged; its exact source head was `d1f79df9ebc2a16ae76738b2ebd586592282241d`.
- [ ] Feature branch cleanup remains pending: squash merge means the branch has 3 graph-ahead commits relative to `main` even though the `src/lib.rs` and `src/mesh.rs` blobs match `main` exactly. The safe-cleanup workflow intentionally preserves branches with commits ahead of `main`; do not bypass that guard. Direct branch-delete action is unavailable in the current GitHub connection.
- [x] Initial Bevy renderer integration completed in PR #9; see the PR #9 merge record below.


## Phase 2 — Renderer Integration / PR #9 — merged

- [x] Created isolated branch `feat/phase-2-terrain-renderer` from the current documentation-updated `main`.
- [x] Opened Draft [PR #9 — display generated voxel terrain on Android](https://github.com/ustzyix/rust-craft-mobile/pull/9).
- [x] Added `src/render.rs` to convert greedy `MeshQuad` records into Bevy triangle meshes with positions, outward normals, UVs, and indices.
- [x] Added unit tests for generated vertex/index counts, missing material groups, and triangle winding versus outward normals.
- [x] Added bounded initial terrain population: a 3×3 chunk surface region with one supporting chunk layer, generated by the server-side `TerrainGenerator`.
- [x] Added separate grass/dirt/stone render meshes per chunk, positioned using chunk world origins.
- [x] Preserved the Green Cube as a visible regression marker and retained the existing touch-rotation system.
- [x] CI Run `46677202856`, Job `142748249949`, completed with `success` on exact PR head `e2468ec2e60b139a7f25aad72902b73cdf7e8061` (PR merge-ref SHA `7a4f5a65adcd26c83d7149b93ce904511a79151f`).
- [x] Host Rust tests: 23 passed, 0 failed, 0 ignored. Renderer tests verify vertex/index counts, empty material groups, and outward triangle winding.
- [x] Normal and Developer APK builds completed; package IDs, ARM64 native libraries, alignment, and APK Signature v2/v3 verification passed.
- [x] Artifact `rust-craft-android-apks`, ID `15505395072`, size 32,997,898 bytes, SHA-256 `9dc32c248fe07695e912e1872e0c9c759cfba0a5e3b6543da4bf1b4f58a549b2`, expires 2027-03-01. [Run and artifact](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46677202856).
- [x] Physical-device validation passed on the target Android device: app opened normally; Grass/Dirt/Stone terrain and Green Cube were visible; left/right and up/down touch rotation directions were correct; no freeze, force-close, or visual anomaly was observed.
- [x] User supplied the Developer Diagnostics log for the same device test session (session start Unix ms `1796139355098`): adapter `Adreno (TM) 640`, Vulkan backend; diagnostics logger initialized; supplied excerpt contains no observed panic, shader/pipeline validation failure, GPU device-lost, surface-lost, or crash event. EGL/Vulkan capability and winit Android lifecycle warnings remain non-fatal in this successful test.
- [x] Device acceptance evidence is user-reported for all six checks; the log is supporting startup/renderer evidence and does not independently measure touch direction.
- [ ] This is a finite initial render area only. Chunk streaming, edits/re-meshing, collision, and large-world performance remain separate tasks.


### PR #9 merge record — 2026-12-01

- [x] User explicitly approved PR #9; squash merge completed successfully.
- [x] PR: https://github.com/ustzyix/rust-craft-mobile/pull/9.
- [x] Tested source head: `e2468ec2e60b139a7f25aad72902b73cdf7e8061`.
- [x] Merge commit and confirmed `main` head: `561961cc908616b34652d4b7f558aad9fc6303e6`.
- [x] GitHub confirms PR #9 is closed and merged; merge commit signature is verified.
- [x] Pre-merge CI Run `46677202856`, Job `142748249949`: success; 23 Rust tests passed, 0 failed; both Android APKs built and verified.
- [x] Pre-merge artifact `rust-craft-android-apks`, ID `15505395072`, SHA-256 `9dc32c248fe07695e912e1872e0c9c759cfba0a5e3b6543da4bf1b4f58a549b2`.
- [x] Physical-device test passed: normal launch, Grass/Dirt/Stone visible, Green Cube visible, four touch directions correct, no freeze or visual anomaly.
- [x] User-supplied Developer Diagnostics log confirms Adreno 640 / Vulkan startup and contains no observed fatal renderer or crash event in the supplied excerpt.
- [x] Post-merge main CI Run `46681613261`, Job `142764220943`, completed successfully on exact merge SHA `561961cc908616b34652d4b7f558aad9fc6303e6`.\n- [x] Post-merge artifact `rust-craft-android-apks`, ID `15505835111`, 32,997,902 bytes, SHA-256 `1426a7c78de53748ce51b289b9aa4cdee2b3c51fcc92227d135533f9adb69593`, expires 2027-03-01.
- [ ] Future work remains: chunk streaming, voxel edits/re-meshing, collision/player movement, and large-world performance validation.


## Draft PR #10 — AABB physics core — 2026-12-01

- [x] Created isolated branch `feat/phase-2-player-physics` from current `main`.
- [x] Opened Draft PR #10: https://github.com/ustzyix/rust-craft-mobile/pull/10.
- [x] Added `src/physics.rs`: AABB bounds, swept axis-separated voxel collision, directional collision flags, grounded detection, gravity, jump gating, and landing response.
- [x] Added nine targeted unit tests covering positive/negative wall collision, floor, ceiling, diagonal sliding, large displacement tunnelling prevention, empty space, jump gating, and landing.
- [x] CI Run `46683874687`, Job `142772340618`, completed successfully on exact PR head `9508963547cf576af12de8a27547f1517fe1b0f4`; all 16 job steps passed, including Rust tests, both APK builds, package/signature verification, and artifact upload.
- [x] Artifact `rust-craft-android-apks`, ID `15505786750`, 32,999,627 bytes, SHA-256 `4dce89f5178b1214c9a67527677163bac74a3dce146154ce9d01c80bbd481014`, expires 2027-03-01.
- [ ] Physical-device regression test, code review, and merge-readiness review remain pending. The PR adds a physics core only; no visible player movement or mobile input integration is claimed.


## Architecture baseline and repository alignment audit — 2026-12-01

The project-wide target architecture and the evidence-based repository audit are now documented in [ARCHITECTURE.md](ARCHITECTURE.md) and [ALIGNMENT_AUDIT.md](ALIGNMENT_AUDIT.md).

- [x] Recorded the user's target direction: original Rust + Bevy voxel engine; Android game-package/resource integration; runtime texture pipeline; controlled mod runtime; server-authoritative game logic with client rendering/input; later LAN/online multiplayer.
- [x] Recorded reference-project boundaries: Starling/Horizon and SMAPI-Android-Launcher are research references only, not codebases to copy blindly. See the license/IP and project-identity constraints in ARCHITECTURE.md.
- [x] Audited the current `main` source tree, Cargo manifest, Android build workflow, branch policy, roadmap, and open PR #10 metadata/CI evidence.
- [x] Confirmed existing foundations: Bevy 0.15 Android build, diagnostics APK, voxel chunks/world, deterministic terrain, CPU greedy meshing, initial Bevy mesh rendering, and an initial in-process ServerPlugin/ClientPlugin split.
- [ ] Not implemented on `main`: Bedrock PackageManager detection/APK or split-APK reading, resource parsing/loading, runtime Texture Atlas, player entity/controller, mobile movement joystick/camera controls, block interaction, mod manager, JSON content schemas, Rhai sandbox, and multiplayer transport/synchronization.
- [ ] Not yet implemented: chunk streaming, world-edit invalidation/re-meshing, persistence/save format, resource-pack compatibility/version policy, permissions/security model for mods, and dedicated/network server lifecycle.
- [ ] PR #10 remains Draft and unmerged. Its CI is green, but the physics code is not yet on `main`; device regression and review remain pending.

**Decision gate before new feature work:** use the audit's dependency order and unresolved research questions. Do not begin Bedrock asset ingestion or mod execution until package visibility/access, resource licensing, archive parsing, memory limits, schema compatibility, and sandbox permissions have been tested and documented. Do not begin multiplayer implementation until player/world authority and deterministic state transitions are defined.


## Current verification snapshot — PR #11 — 2026-12-01

- Active branch: `feat/phase-2-player-controller`; Draft PR [#11](https://github.com/ustzyix/rust-craft-mobile/pull/11).
- Latest branch head: `26f3be7076fceb14ec8e6e647d8f8ef981bb9b04`; PR remains open, Draft, and unmerged. Exact-head CI Run `46695725771` passed 35/35 Rust tests, both Android APK builds, package ID checks, native library checks, alignment checks, v2/v3 signatures, and artifact upload.
- CI Run [`46691025167`](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46691025167), Job `142798146921`: success on the exact PR head. Host Rust tests: 34 passed, 0 failed, 0 ignored. Normal and Developer ARM64 APK builds, package ID checks, native library checks, alignment checks, APK v2/v3 signature verification, and artifact upload passed.
- Artifact [`rust-craft-android-apks`](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46691025167/artifacts/15511605512), ID `15511605512`, 33,037,289 bytes, SHA-256 `9a91a06b62ef6aba6621fbfab3e978a443c5de78acabad543fd6b1dfae833537`, expires 2027-03-01.
- Two Cargo warnings remain: `serde_json` and `zip` are currently unused in the compiled code. Keep only if intentionally reserved for upcoming resource/pack work; otherwise remove when dependency scope is reviewed.
- CI is not physical-device validation. Player visibility, landing, camera follow, touch behavior, and stability have not yet been confirmed by the user on Android. The current build has no virtual joystick or touch-look controls.
- PR #11 must remain Draft. Do not merge until physical-device validation is recorded and the user explicitly approves.


### PR #11 input-boundary refactor verification — 2026-12-01

- [x] Latest Draft head `26f3be7076fceb14ec8e6e647d8f8ef981bb9b04` passed CI Run [`46695725771`](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46695725771), Job `142815044691`.
- [x] Host Rust tests: 35 passed, 0 failed, 0 ignored, including diagonal keyboard movement normalization.
- [x] Normal and Developer ARM64 APKs built; package IDs, native libraries, alignment, APK v2/v3 signatures, and artifact upload passed.
- [x] Artifact [`rust-craft-android-apks`](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46695725771/artifacts/15513707472), ID `15513707472`, 33,045,151 bytes, SHA-256 `33781e699d8b28b4af8e0f98f36060e9b0e7816c883c86dc3f1b34b3c48db33c`, expires 2027-03-01.
- [ ] Physical-device Developer APK validation remains pending. PR #11 remains Draft and unmerged.


## External reference-project research update — 2026-12-02

A deeper review of the two remaining reference projects is now recorded:

- [SMAPI_ANDROID_LAUNCHER_RESEARCH.md](SMAPI_ANDROID_LAUNCHER_RESEARCH.md) — source-level review of Android package/split handling, assembly and asset preparation, lifecycle integration, mod management, diagnostics, build requirements, and GPL-3.0 boundaries.
- [STARLING_RESEARCH.md](STARLING_RESEARCH.md) — documentation/architecture review of Starling/Horizon, including touch controls, rendering/performance methodology, world/resource pipelines, diagnostics, mod architecture, CI, and the current license boundary.
- [LEVI_LAUNCHER_RESEARCH.md](LEVI_LAUNCHER_RESEARCH.md) remains the Bedrock package/resource/world-tools reference.

**Important scope note:** Starling's current CONTRIBUTING guide imposes source-reading restrictions for PolyForm and other listed licenses. This audit therefore inspected published documentation, repository structure, and license history only; it did not inspect Starling/Horizon implementation source. No source reuse is approved from any of the three reference projects.

**Updated research priorities:**
1. Complete PR #11 device validation and implement pointer-ID-aware mobile input on a separate reviewed change.
2. Use SMAPI/LeviLauncher only for independent Android package, split-APK, preparation-cache, task-progress, and diagnostics design; prove all Minecraft package access on Android 13.
3. Use Starling's published design documentation for input ownership, atomic resource reload, diagnostics, and test methodology; do not import Java Edition behavior or source.
4. Define our own Bedrock-inspired resource schemas, pack validation rules, and fallback behavior before implementing the resource loader.
5. Keep JSON + sandboxed Rhai; do not introduce Mono/Harmony, native .so mod loading, or Starling's mod stack.


## Latest verified execution state — 2026-12-02

### Documentation research CI
- [x] Documentation commit `a254c7b1614fae78d2e867f7af71a0e748f5304e` is on `main`.
- [x] Main CI Run [`46699022199`](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46699022199) completed successfully on that exact commit.
- [x] Documentation-only changes did not alter application source or APK behavior.

### PR #11 device acceptance gate
- [x] Exact PR head `26f3be7076fceb14ec8e6e647d8f8ef981bb9b04` CI passed in Run [`46695725771`](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46695725771).
- [x] 35/35 Rust tests passed; Normal and Developer ARM64 APKs built and passed package/native-library/alignment/signature checks.
- [x] Artifact [`rust-craft-android-apks`](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46695725771/artifacts/15513707472), ID `15513707472`, SHA-256 `33781e699d8b28b4af8e0f98f36060e9b0e7816c883c86dc3f1b34b3c48db33c`, expires 2027-03-01.
- [ ] Physical-device validation is still required for visible Player, terrain landing, camera follow, and stability. No mobile joystick or camera-look control is implemented yet.
- [ ] Keep PR #11 Draft and unmerged until device evidence and review are complete, followed by explicit merge approval.

**Next execution step:** install the Developer APK from the PR #11 artifact on the Android 13 target device and record the acceptance observations. Do not treat the green CI run as a substitute for this device gate.


## Maintenance audit — roadmap / PR lifecycle / branches — 2026-12-02

This section is the current authoritative maintenance snapshot and supersedes older "latest" status statements above where they conflict.

### Verified integration baseline
- Current GitHub main head at audit time: 972fcdd0ec6f6fbc85f3568ea516e69862c30875.
- PR #9 (terrain renderer) merged as 561961cc908616b34652d4b7f558aad9fc6303e6.
- PR #10 (AABB physics) merged as 27036b1245cc273c1ca4b19b24ef6aacf7e7c6c1.
- PR #11 (player controller) merged as 85df5572690b3ee001d392ff0887df6c5d064897; mobile joystick, camera look, jump, and touch ownership were subsequently confirmed by the user on device.
- PR #13 (resource manifest validator) merged as d9831e85545bfa52263fb1bb041e0f2c5289317e.
- PR #12 (resource pipeline architecture plan) merged as current main head 972fcdd0ec6f6fbc85f3568ea516e69862c30875.
- PRs #12 and #13 are closed/merged; their source branches remain as historical refs and are not safe-cleanup candidates under the current graph-ahead policy.

### Phase 3C — image decode, atlas, and GPU strategy evidence
Status: prototypes and runtime smoke-test evidence exist on Draft PRs; production renderer strategy NOT selected.

- [ ] PR #14 — CPU PNG / atlas prototype. Branch feat/phase-3c-image-atlas-prototype, head 6e07f40187d53d173be6e52290266c12f099fc12. Exact-head CI Run 46727138714 succeeded, including Rust tests, Normal/Developer APK builds, APK verification, and artifact upload. User installed the Developer APK and reported normal operation. This validates the app baseline only; it does not validate GPU atlas sampling. The PR is implementation-complete as a CPU prototype but remains Draft pending review and explicit merge approval.
- [ ] PR #16 — isolated WGSL/Naga shader strategy spike. Branch feat/phase-3c-gpu-strategy-spike-main, head 7a22d29b2e93783f1f224f6416bb02279ff28d8f. Exact-head CI Run 46727984020 succeeded, including Rust tests and both APK builds. It validates WGSL parsing/type validation only; no actual Bevy material pipeline or GPU execution. No production strategy is selected. Keep distinct from the similarly named orphan branch feat/phase-3c-gpu-strategy-spike.
- [ ] PR #17 — Bevy GPU runtime diagnostic plan. Documentation-only branch feat/phase-3c-gpu-runtime-diagnostic-plan, head 405b429bf949105635edd1b2c729875fa9a641be. CI Run 46729415699 succeeded. Plan is complete as a design gate; documentation-only merge candidate.
- [ ] PR #18 — isolated GPU diagnostic APK. Branch feat/phase-3c-gpu-runtime-diagnostic, head ae567fb58de89e53b27d81176b144ae8349d4028. Exact-head CI Run 46737914724 succeeded and built Normal, Developer, and separate GPU diagnostic APKs. User device screenshot showed both Atlas and Texture Array diagnostic visuals and user reported normal operation. The PR itself states that six-face orientation coverage, deliberate boundary/bleed cases, filtering/camera stress, and complete device-side matrix remain outstanding. Treat this as a successful initial Bevy pipeline/runtime smoke test, not full Phase 3C acceptance. Keep Draft.
- [ ] Merge order and integration review are required before merging #14/#16/#18 because they independently touch shared files such as Cargo.toml and src/lib.rs. Review/rebase each against the resulting main after each merge; do not assume all independent Draft branches will merge cleanly.
- [ ] Do not choose Atlas or Texture Array for production until PR #18's remaining matrix and target-device evidence are completed and recorded.

### Phase 3D — bounded resource pack validation / import planning
Status: platform-neutral validator and import plan are implemented on Draft PRs; Android SAF bridge and runtime import are NOT implemented.

- [ ] PR #19 — documentation-only bounded import plan. Branch feat/phase-3d-resource-pack-import-plan, head 456485a024d71e804865f81e7ad4af0843bf74e0. Exact-head CI Run 46790114722 succeeded after the latest plan update. Documentation-only merge candidate.
- [ ] PR #20 — bounded ZIP, manifest, and PNG validation. Branch feat/phase-3d-bounded-zip-validator, head 2d8cfce286bc07d77fe4761f4ccccfe6b77926e7. Exact-head CI Run 46789282578 succeeded: Rust tests, Normal/Developer APK builds, APK verification, and artifact upload. Platform-neutral only; no SAF, filesystem extraction, runtime activation, or gameplay changes. Before merge, reconcile overlap with PR #14's CPU PNG decoder so the project does not retain two competing bounded PNG-decoding implementations.
- [ ] Android SAF Activity/JNI feasibility spike is not started. The current app uses Bevy 0.15 NativeActivity / cargo-apk; prove the picker callback and return-to-game lifecycle before implementing stream staging.
- [ ] No Minecraft Play Store APK extraction, private app-data access, Android protection bypass, or proprietary asset redistribution.

### PR lifecycle decisions from this audit
- PR #17 and #19: documentation-only; exact-head CI passed; recommended merge candidates after final diff review.
- PR #14 and #16: prototype code with exact-head CI passed; merge candidates only after shared-file integration order is decided and the user explicitly approves each application-code PR.
- PR #18: keep Draft; initial runtime smoke test passed, but its stated full validation matrix remains incomplete.
- PR #20: exact-head CI passed; keep pending PNG-decoder overlap review with PR #14 and explicit user approval.
- No PR was merged or closed as part of this audit.

### Branch cleanup
- Read-only cleanup preview Run 46791568079 succeeded on main; zero branches were eligible for deletion.
- All non-main branches were preserved because they either have open PRs, lack a matching merged PR at the current branch SHA, or have commits ahead of main.
- Do not issue /branch-cleanup confirm for this snapshot; there are no eligible candidates.
- The cleanup workflow's confirm path rechecks branch SHA and open-PR state but does not repeat all preview checks (matching merged PR, zero-ahead comparison, and successful post-merge CI) immediately before deletion. Harden that workflow before any future deletion is authorized.


## Merge and maintenance update — 2026-12-02 (after PR #17 and #19)

- [x] User explicitly approved merging documentation-only PRs #17 and #19.
- [x] PR #17 (Phase 3C Bevy GPU runtime diagnostic plan) was changed from Draft to Ready and squash-merged. Exact tested head: `405b429bf949105635edd1b2c729875fa9a641be`; exact-head CI Run `46729415699` passed. Merge commit: `424fa472a2f6b7cab36d933611da9d58dae27559`.
- [x] PR #19 (Phase 3D resource-pack import pipeline plan) was changed from Draft to Ready and squash-merged. Exact tested head: `456485a024d71e804865f81e7ad4af0843bf74e0`; exact-head CI Run `46790114722` passed. Merge commit: `699b45a0457c2fcd02ebcd7a9ad4b763da1da352`.
- [x] Current `main` head after both merges: `699b45a0457c2fcd02ebcd7a9ad4b763da1da352`.
- [x] Main CI on the preceding maintenance-docs commit `1c2005c6175cc1c5ec0d7ba1550e0ed005a1278f`, Run `46791834981`, completed successfully (job `build-apks`).
- [ ] Post-merge main CI for the new head `699b45a0457c2fcd02ebcd7a9ad4b763da1da352` must be checked before treating the two integrations as fully verified on main.
- [ ] PR #14, #16, #18, and #20 remain open Draft code/prototype work. No code PR was merged in this maintenance pass.
- [ ] Branch cleanup preview Run `46791568079` found zero eligible branches; no branches were deleted. Retain all branches pending a fresh inventory and hardened confirm checks.

### Updated phase interpretation
- Phase 3C is in design/prototype validation, not production renderer selection. PR #17's diagnostic plan is now on main; PR #18 still lacks the full target-device acceptance matrix.
- Phase 3D planning is now on main via PR #19. The bounded parser/manifest/PNG implementation remains in Draft PR #20 and must be reconciled with PR #14's PNG decoder before any code merge.
- Android SAF bridge feasibility remains a separate next gate. No SAF runtime implementation or proprietary Minecraft asset access is authorized or claimed complete.


## Consolidated resource pipeline candidate — 2026-12-02

- [x] Audited overlap between PR #14 (CPU PNG/atlas prototype) and PR #20 (bounded ZIP/manifest/PNG loader): both independently implemented the same bounded PNG decoder and added the same `image` dependency.
- [x] Created Draft PR #21, `feat(resources): consolidate bounded pack loading and CPU atlas`, from the current `main` head. It contains one canonical PNG decoder in `src/resource_image.rs`, ZIP/manifest validation in `src/resource_archive.rs`, and atlas packing in `src/resource_atlas.rs` consuming the shared decoded-texture type.
- [x] PR #21 exact source head: `2d1bacddc7618b4872e330e25cb480e98775b936`; initial PR CI Run `46793200389` started.
- [ ] Do not merge PR #21 until exact-head CI, code review, and explicit user approval.
- [ ] Keep PR #14 and #20 open but on hold as source references until PR #21 is validated. If #21 is accepted, close the superseded PRs only after confirming all intended changes are represented.
- [ ] PR #16 WGSL/Naga parser spike remains separate and exact-head CI passed; no production GPU choice is made.
- [ ] PR #18 device diagnostic branch remains Draft until the expanded six-face, atlas-bleed, boundary/filtering, and stability matrix is complete.
- [ ] PR #17 and #19 are merged; post-merge Main CI passed through Run `46792567236` on Main head `85187e341ec06174cba03cdf69d87be5fd348dad`.

The consolidation is CPU/platform-neutral only. It does not implement Android SAF, extract files to disk, activate Bevy GPU resources, or access proprietary Minecraft assets.


## Consolidated resource pipeline — CI and review update — 2026-12-02

- [x] First integration CI Run `46793200389` caught compile errors in the new atlas adapter (shared image-limit import and two fixture fields). The errors were corrected on the feature branch; no changes were made to `main` application code.
- [x] Corrected PR #21 exact head: `fbed9ce6123b8b645739b0499db6549879442dbe`.
- [x] Exact-head CI Run `46793356294` completed successfully: 71/71 Rust unit tests; Normal and Developer ARM64 APK builds; package/ABI/signature verification; artifact upload.
- [x] Artifact `rust-craft-android-apks`, ID `15561044873`, 33,097,896 bytes; ZIP SHA-256 `2bd843d85608cc1a689d488461fd30043ee065781ebd69724a7fdd5abf18eead`.
- [x] PR #21 changed from Draft to Ready for review. It is mergeable, but has not been merged.
- [ ] Await explicit user approval before merging PR #21.
- [ ] Keep PR #14 and #20 open as source PRs until #21 is approved and merged; then close the superseded PRs after checking their intended changes are fully represented.
- [ ] No Android device test is required for this CPU-only loader/atlas integration yet; it does not activate GPU resources or alter gameplay. A later renderer integration will require device acceptance.

### Current Phase 3C / 3D interpretation
- PR #21 combines bounded ZIP/manifest validation, the one canonical bounded PNG decoder, and deterministic CPU atlas layout.
- PR #16 remains an isolated WGSL/Naga parser/validator spike; it does not select the production shader strategy.
- PR #18 remains the separate Bevy GPU diagnostic APK; its expanded target-device matrix is still incomplete.
- Android SAF bridge feasibility and actual resource activation remain future gates. No SAF implementation or proprietary asset access is claimed complete.


## PR #21 merged — bounded CPU resource pipeline integrated (2026-12-02)

- [x] User explicitly approved merging PR #21. Squash merge succeeded; merge commit: `e5e3d9d0ba4b9c1cdf6aa4d3771970505ee881f8`.
- [x] Source head was unchanged and matched the exact-head CI-tested SHA `fbed9ce6123b8b645739b0499db6549879442dbe` at merge time.
- [x] Pre-merge exact-head CI Run `46793356294` passed: 71/71 Rust tests, Normal and Developer ARM64 APK builds, package/ABI/signature verification, and artifact upload. Artifact ID `15561044873`; SHA-256 `2bd843d85608cc1a689d488461fd30043ee065781ebd69724a7fdd5abf18eead`.
- [x] Main CI Run `46793707186` passed on pre-merge documentation head `e3fe5d63c9abc2eb4c3d522331751a38f7f5d2d9`; this does not replace the required post-merge run.
- [x] Integrated modules: bounded in-memory ZIP/manifest validation, one canonical bounded PNG decoder, and deterministic CPU atlas packing sharing the decoded texture type.
- [x] Post-merge Main CI Run `46794867164` passed on exact merge commit `e5e3d9d0ba4b9c1cdf6aa4d3771970505ee881f8`; host Rust tests, Normal/Developer ARM64 APK builds, APK verification, and artifact upload all passed. Artifact `15563312321`, 33,097,335 bytes, SHA-256 `0d2b91791ecc06a34f9321b7019c6f86e20e66cf23887e05125213cecbcfbfea`.
- [ ] Android device validation of the newly integrated CPU resource pipeline remains outstanding. Existing touch/player device tests do not validate resource-pack decoding or atlas behavior.
- [ ] PR #14 and PR #20 remain open as source/reference PRs pending final diff reconciliation; do not close them until every unique intended change is confirmed represented by PR #21.
- [ ] Android SAF import, filesystem persistence, Bevy GPU activation, production texture/shader strategy, and user-selected resource-pack import remain future gated work. No Minecraft proprietary assets or Play Store package access are part of this integration.


## Resource pipeline consolidation follow-through — 2026-12-02

- [x] Reconciled PR #14 unique CPU atlas work against merged `src/resource_atlas.rs`: deterministic packing, edge-extruded gutters, bounds checks, and fragment-stage tile-repeat UV reference are retained in the consolidated module and tests.
- [x] Reconciled PR #20 bounded ZIP/manifest and PNG resource-pack loading against merged `src/resource_archive.rs` and `src/resource_image.rs`.
- [x] Closed PR #14 and PR #20 as superseded by merged PR #21; explanatory comments were posted on both PRs. Neither was merged independently.
- [x] No branch was deleted; source branches remain for audit until the safe cleanup workflow confirms every deletion predicate.
- [x] Updated Phase 3 status: CPU-side archive, image decode, and atlas stages are merged; Android SAF, GPU activation, shader strategy, and target-device resource validation remain incomplete.


## GPU runtime diagnostic refresh — PR #22 (2026-12-02)

- [x] Opened Draft PR #22 from `feat/phase-3c-gpu-runtime-diagnostic-v2`, based on current main after PR #21.
- [x] Carried forward the isolated Bevy 0.15 Atlas / Texture Array diagnostic, six-orientation UV fixture, synthetic high-contrast atlas edge bands, and device-validation notes.
- [x] Reconciled `Cargo.toml`, `src/lib.rs`, and `.github/workflows/build-apk.yml` with the merged resource modules and PNG dependency. The workflow now builds/verifies Normal, Developer, and GPU Diagnostic APKs independently.
- [x] Exact-head CI Run `46796809338` passed on head `e0168e9007723da4266985debf60bfd3ecdf3e60`: Rust unit tests, Normal/Developer/GPU Diagnostic ARM64 APK builds, package/ABI/signature verification for all three APKs, and artifact upload. Artifact ID `15563983421`, 33,099,804 bytes, SHA-256 `c4c497ff3bebaa0c54ad306bfafcbfc5867081e00c2450fdecf6353dd7ddaf9f`.
- [ ] Install and validate the refreshed GPU Diagnostic APK on the target Android device. Prior PR #18 screenshot evidence is historical only; atlas boundary assessment was inconclusive. The refreshed artifact is available from Run `46796809338`.
- [ ] Keep PR #16 and original PR #18 Draft/source-only until their work is either refreshed/reconciled or explicitly retired. No GPU strategy is selected and no production renderer change is authorized.


## Branch audit and cleanup gate — 2026-12-02

- [x] Queried the live GitHub branch list, all PR states, and recent workflow runs.
- [x] Inventory contains 16 remote branches including `main`; 15 non-main branches were mapped to their PR or marked as unmapped.
- [x] Confirmed Main documentation CI runs `46797200107` and `46797205630` both completed successfully.
- [x] Classified active GPU diagnostic branches (#16, #18, #22), merged historical branches, and closed/superseded source branches (#14, #15, #20).
- [x] Found a safety gap in `.github/workflows/safe-branch-cleanup.yml`: confirm rechecks branch SHA and open-PR count but does not revalidate merged-PR identity, ahead comparison, or successful post-merge CI immediately before each deletion.
- [x] Recorded the authoritative inventory and cleanup rules in `BRANCH_GUIDE.md`.
- [ ] Harden cleanup workflow for squash-merged branches, with every predicate revalidated immediately before deletion.
- [ ] Run a fresh read-only preview after the workflow fix.
- [ ] Obtain explicit owner approval before deleting any branch.
- [ ] Reconcile closed/unmerged source branches #14, #15, and #20 separately; the merged-PR cleanup command must not delete them.
- [ ] Keep PR #18 and #22 branches until refreshed GPU device evidence is conclusive.

No branch deletion was performed in this audit.


## Phase 3C — Android overlay rendering stability — 2026-12-02

- [x] User reproduced green flicker / green image corruption when another app overlays the game using YouTube Picture-in-Picture.
- [x] User reports the symptom occurs in all three APK variants: Normal, Developer, and GPU Diagnostic.
- [x] Baseline without an overlay is reported normal.
- [x] Classified as a cross-build Android overlay rendering investigation, separate from Atlas vs Texture Array sampling acceptance.
- [x] Read-only source inspection found `main` configures the Bevy primary window as `BorderlessFullscreen(MonitorSelection::Primary)`. This is an investigation point only, not a confirmed root cause.
- [x] Added the isolated investigation protocol in [docs/PHASE_3C_ANDROID_OVERLAY_STABILITY.md](docs/PHASE_3C_ANDROID_OVERLAY_STABILITY.md).
- [ ] Inspect Bevy 0.15 / winit Android lifecycle and Vulkan surface/swapchain behavior around PiP and app switching.
- [ ] Capture a reproducible screen recording and correlate event timing with Developer diagnostics / system Logcat where available.
- [ ] Implement lifecycle instrumentation on an isolated branch before attempting behavior changes.
- [ ] If evidence supports a fix, build all three APK variants and repeat PiP enter/exit, app-switch, recovery, and touch-control device tests.
- [ ] Do not merge or change production window/rendering behavior without exact-head CI, device evidence, review, and explicit user approval.

Current assessment: cross-build symptom confirmed on one target device; root cause unconfirmed. Android window lifecycle / Vulkan surface-swapchain / compositor interaction is the leading investigation area. No renderer strategy or production behavior has been changed.


### Overlay investigation update — supplemental video and source audit

- [x] Added frame observations reported from `1000176271.mp4` and `1000176272.mp4`: the main Voxel recording shows a transient full-game-viewport green/yellow mosaic at 00:00, with the scene and touch HUD restored at 00:01 while PiP remains visible.
- [x] Recorded evidence limits: video frames do not identify the failing internal layer, UBWC/tiling mode, swapchain image state, or synchronization state.
- [x] Read-only source audit confirms the manifest enables Bevy 0.15 with `bevy_winit`, `bevy_render`, and `android-native-activity`; Developer Diagnostics already filters INFO logs for `wgpu`, `wgpu_core`, `wgpu_hal`, `bevy_render`, and `bevy_winit`.
- [x] CI Run `46890851423` passed both `build-apks` and `validate-cleanup-workflow` for the supplemental evidence commit. CI success is not device rendering evidence.
- [x] Confirmed Bevy `0.15.3` was resolved in that CI build log.
- [ ] Capture the exact resolved `wgpu`, `winit`, and `android-activity` dependency versions before implementing version-specific instrumentation; the repository has no root `Cargo.lock`.
- [ ] Determine whether the current custom diagnostics layer persists relevant Bevy/wgpu/winit lifecycle and surface messages to the Developer diagnostic log.
- [ ] Add observation-only event correlation only after confirming the public APIs available in the resolved versions. Do not assume Bevy window events expose raw Android Surface lifecycle or Vulkan acquire/present result codes.

Updated assessment: transient presentation/rendering failure associated with the PiP-active scenario is supported by the supplied frame analysis. The responsible subsystem remains unproven. No behavior-changing fix is justified.


### Developer Diagnostics audit

- [x] Read `src/diagnostics.rs`: Developer APK already has a timestamped tracing-event file sink, bounded to 1 MiB per launch.
- [x] Confirmed the logger does not itself subscribe to Bevy window lifecycle messages or query Vulkan/SurfaceFlinger state; it records tracing events emitted by configured targets.
- [x] Confirmed app-level logging explicitly does not provide system-wide Logcat access.
- [ ] If further instrumentation is needed, extend the existing Developer Diagnostics path with bounded transition-only markers; do not add per-frame logging or a duplicate logger.


- [x] Read `src/lib.rs`: Developer Diagnostics installs the existing file-backed tracing layer and only schedules startup diagnostics; there are no current app systems subscribing to window focus/resize/scale-factor or Android lifecycle events.
- [x] CI Run `46891854515` completed successfully: Android APK build and cleanup-workflow validation both passed.
- [ ] Await Draft PR #27 dependency-audit workflow artifact before choosing exact Bevy/winit/wgpu event APIs.


- [x] CI Run #226 resolved exact Android target dependencies: Bevy 0.15.3, wgpu 23.0.1, winit 0.30.13, android-activity 0.6.1; Rust/Cargo 1.100.1.
- [x] Verified Bevy 0.15.3 `WindowEvent` API and event ordering against versioned upstream source.
- [x] Created separate Draft PR #28 for transition-only Developer Diagnostics logging; no renderer/window/swapchain behavior changes.
- [ ] Complete PR #28 CI and on-device PiP log capture before deciding whether lower-level Vulkan/SurfaceFlinger instrumentation is needed.


- [x] Draft PR #28 observation-only lifecycle logger passed CI Run #230 (both jobs; Normal and Developer APK build/signature checks).
- [x] Extracted Developer APK artifact ID `15609712718`; SHA-256 `27da00d6bcc7af6558a75caa6f7db4fe4851b30adc4db7379ff162fd84fbd2cc`.
- [ ] Install and test this Developer APK on the Android device with YouTube PiP; inspect exported `diagnostics/rustcraft.log`. Device validation remains outstanding.

### On-device PiP lifecycle log review — 2026-12-02

- [x] User installed and tested the PR #28 Developer Diagnostics APK and supplied its app-generated lifecycle log.
- [x] Confirmed device/runtime context: Adreno 640, Qualcomm Vulkan driver build 83a0eede45, driver date 2021-11-18.
- [x] Log records app Running at 671 ms, focus true at 1205 ms, focus false at 6351 ms, Suspended at 6926 ms, Running again at 42173 ms, and focus true at 42314 ms; later focus transitions and a final Suspended event occur around 66–76 seconds.
- [x] User confirms green flicker occurs with YouTube PiP, touch controls remain responsive throughout, and dismissing PiP removes the flicker.
- [x] No resize, scale-factor, occlusion, window-create/destroy, explicit surface-lost, device-lost, or Vulkan acquire/present failure marker appears in the supplied excerpt. This is not proof those lower-level events did not occur.
- [ ] Run a synchronized reproduction with approximate elapsed timestamps for PiP open, first flicker, PiP/game touch interaction, PiP dismissal, and visual recovery.
- [ ] If still reproducible, collect external Android Logcat around those timestamps, including relevant ActivityTaskManager, SurfaceFlinger, AndroidRuntime, and vendor graphics/Vulkan messages.
- [ ] Decide whether lower-level diagnostic instrumentation is warranted only after correlating the user-visible symptom with synchronized app/system evidence.
- [ ] No renderer, shader, window mode, present mode, swapchain, or gameplay fix is justified or authorized yet.

Current assessment: input remains functional during the visual symptom, so input and presentation should be investigated as separate paths. The log confirms lifecycle focus/suspend/resume transitions but does not correlate them precisely with PiP flicker. Root cause remains unconfirmed; PRs #26 and #28 remain Draft and unmerged.

### PiP immediate on/off reproduction clarification — 2026-12-02

- [x] User clarified the repeatable trigger relationship: opening/showing YouTube PiP makes green flicker begin immediately; dismissing PiP makes flicker stop immediately.
- [x] Touch controls and on-screen game interaction remain responsive during the visual symptom.
- [x] Preserved the earlier short-video frame observation separately; it showed apparent recovery in sampled later frames while PiP remained visible. The latest direct on/off test is stronger evidence of repeatable trigger correlation, but a continuous recording is needed to reconcile the differing observations.
- [x] Updated docs/PHASE_3C_ANDROID_OVERLAY_STABILITY.md with the new observation and evidence limits.
- [ ] Capture one continuous recording spanning baseline, PiP open, sustained PiP-visible interval, and PiP dismissal, with approximate action timestamps.
- [ ] If possible, collect external Logcat and SurfaceFlinger diagnostics over the same interval to correlate system composition and graphics events.
- [ ] Keep input and presentation investigations separate; do not modify Touch, Gameplay, Renderer, shader, window mode, present mode, or swapchain behavior without subsystem-specific evidence.

Updated assessment: PiP visibility is a strong, repeatable trigger correlated with immediate green flicker, and dismissal with immediate recovery. Root cause remains unconfirmed; PRs #26 and #28 remain Draft and unmerged.


### Bevy/wgpu surface acquisition diagnostic audit — 2026-12-02

- [x] Inspected versioned Bevy v0.15.3 and wgpu v23.0.1 source for surface acquisition and window extraction behavior.
- [x] Confirmed Bevy prepare_windows obtains wgpu SurfaceTexture, retries Outdated after surface reconfiguration, warns on retry failure, and panics for other unrecoverable acquisition errors.
- [x] Confirmed the public acquired SurfaceTexture exposes the wgpu suboptimal flag through Bevy's wrapper; ExtractedWindows also exposes frame availability, dimensions, present mode, and format.
- [x] Extended Draft PR #28 with transition-only, read-only surface snapshot logging in Developer Diagnostics, ordered after prepare_windows. No GPU operation or renderer behavior is changed by the observer.
- [ ] Await exact-head CI Run #238 (46898036554) for commit b261b481a7a4407459c2f8c383048ee58bc208a9.
- [ ] If CI passes, build/install the refreshed Developer APK and repeat immediate PiP open/close reproduction; inspect surface state transitions around the action.
- [ ] Treat absence of suboptimal/acquisition-state changes as limited evidence only; presentation, driver, and compositor failures may remain invisible at this API layer.

No production code change, merge, or renderer fix is authorized or performed.


### Live-stream versus recorded-video PiP differential — 2026-12-02

- [x] Recorded/clip-video PiP tested: no green corruption observed.
- [x] Live-stream PiP tested: green corruption observed.
- [ ] Repeat controlled A/B comparison with the same game scene, PiP placement/size, and approximate duration; record action timestamps.
- [ ] Capture one continuous recording and Developer Diagnostics log spanning no-PiP baseline, recorded-video PiP, live-stream PiP, and dismissal/recovery.
- [ ] Where practical, repeat with another live stream and another recorded clip to check reproducibility.
- [ ] Correlate the A/B sequence with PR #28 surface snapshots; interpret changes as correlation only.

Updated assessment: PiP presence alone is no longer sufficient to explain the observed trigger, because recorded-video PiP did not reproduce the issue while live-stream PiP did. Investigate live-playback-associated timing, buffering, decoder/output, and composition differences as hypotheses only. Root cause remains unconfirmed; no renderer or gameplay changes are justified.
