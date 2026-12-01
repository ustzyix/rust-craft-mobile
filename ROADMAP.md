# Rust Craft Mobile — Roadmap & Project Status

Last updated: 2026-12-01 (UTC)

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
- [ ] PR workflow run must complete successfully.
- [ ] APK artifact must be present and inspected for package ID `com.ustzyix.rustcraft`, ARM64 ABI, Android manifest, and native library.
- [ ] Install APK on an Android device and verify the app launches and displays the 3D smoke-test scene.

**Completion rule:** Phase 1 is complete only after a successful APK build, artifact validation, and real-device launch/smoke-test evidence. A successful CI build alone is insufficient.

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
- [ ] Install APK on a physical Android device and confirm app launches and renders the green-cube smoke-test scene.
- Phase 1 remains **IN PROGRESS — NOT COMPLETE** until the physical-device test is evidenced.
