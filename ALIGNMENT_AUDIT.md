# Rust Craft Mobile — Repository Alignment Audit

Audit date: 2026-12-01  
Repository: `ustzyix/rust-craft-mobile`  
Audited integration commit: `27036b1245cc273c1ca4b19b24ef6aacf7e7c6c1`  
Open implementation PR: [#11 — voxel player controller and camera rig](https://github.com/ustzyix/rust-craft-mobile/pull/11)

## 1. Executive assessment

**Overall: PARTIALLY ALIGNED.** The current repository is a working early-stage Rust/Bevy voxel prototype with a useful foundation. It is not yet the full Android-integrated, resource-driven, mod-capable, multiplayer architecture described in ARCHITECTURE.md.

The audit reviewed the current `main` file tree, Rust modules, `Cargo.toml`, Android APK workflow, diagnostics documentation, Roadmap, Branch Guide, Merge Policy, PR #10 metadata/diff, and PR #10 CI run/artifact metadata. This is a source/configuration audit, not a fresh device test, full external legal opinion, or proof of runtime access to another app's APK contents.

## 2. Alignment matrix

| Target area | Evidence in repository | Assessment |
|---|---|---|
| Rust + Bevy Android app | Bevy 0.15; ARM64 Android APK workflow; Normal and Developer package IDs | **Implemented foundation** |
| Developer diagnostics | `src/diagnostics.rs`; app-specific bounded log; diagnostics guide | **Implemented** |
| Voxel data model | `src/voxel.rs`; 16³ chunks, block IDs, world coordinates and storage | **Implemented** |
| Terrain generation | `src/terrain.rs`; deterministic seeded height-map generation | **Implemented** |
| Face culling / greedy meshing | `src/mesh.rs`; CPU-side chunk mesh descriptions and tests | **Implemented** |
| Bevy terrain rendering | `src/render.rs`; CPU mesh to Bevy mesh conversion; finite initial region in `src/lib.rs` | **Implemented, limited** |
| Server/client separation | `ServerPlugin` and `ClientPlugin` in `src/lib.rs` | **Partial logical split**; same Bevy app/process, no network boundary |
| Physics core | `src/physics.rs`; AABB swept collision and kinematic body merged in PR #10 | **Implemented foundation; CI and device regression verified** |
| Integrated player/controller | PR #11 head `ed9de5fb561f7fde63dc7560c904c606d0c36803` adds Player spawn, KinematicBody simulation, keyboard debug movement, and camera follow; 34/34 tests and both APK builds pass on exact head | **Implemented on unmerged Draft PR #11; device validation pending** |
| Mobile movement joystick / camera look | Existing touch drag rotates only the DemoCube | **Not implemented** |
| Mining / placing interactions | No interaction/raycast/edit pipeline found | **Not implemented** |
| Chunk streaming / live remeshing | Initial 3×3 region and one support layer spawned once at startup | **Not implemented** |
| Bedrock package detection | `jni` and `ndk-context` dependencies are declared; no PackageManager bridge or package query code found | **Not implemented** |
| Base/split APK resource access | No reader, file-descriptor access layer, or runtime archive integration found | **Not implemented** |
| Resource-pack parsing | `serde`, `serde_json`, and `zip` dependencies are present; no resource manifest/schema/loader modules found | **Dependencies only; no feature** |
| Runtime Texture Atlas | Bevy sprite/render features exist; no atlas builder or texture registry found | **Not implemented** |
| Fallback assets | Current hard-coded material colors and Green Cube test marker exist; no managed fallback texture pipeline | **Minimal placeholder only** |
| Mod manager / `.mcpack` | ZIP dependency exists; no import, manifest, enable/disable, or dependency manager found | **Not implemented** |
| JSON content definitions | `serde_json` dependency exists; no versioned game-content schema found | **Not implemented** |
| Rhai / script sandbox | No Rhai/Wasmi dependency or script capability boundary found | **Not implemented** |
| Multiplayer transport | No networking transport/protocol implementation or dependency found | **Not implemented** |
| Persistence / saves | No world save/load subsystem found | **Not implemented** |

## 3. Current source architecture observations

### Confirmed on main

- `src/lib.rs` initializes Bevy and registers `ServerPlugin` and `ClientPlugin`.
- `ServerPlugin` initializes `VoxelWorld` and `TerrainGenerator`, then creates a finite 3×3 chunk surface region with one support layer below.
- `ClientPlugin` builds terrain meshes/materials and the camera/light scene, and registers the touch-drag DemoCube rotation system.
- `src/voxel.rs`, `terrain.rs`, `mesh.rs`, and `render.rs` form a reasonable progression from authoritative block data to generated chunk meshes and Bevy rendering.
- `Cargo.toml` declares `jni` and `ndk-context` for Android, plus `serde`, `serde_json`, and `zip`; dependencies alone do not establish package detection, archive access, or content loading.
- The Android workflow builds and verifies separate Normal and Developer ARM64 APKs. It does not currently build or test resource ingestion, mod execution, or multiplayer.

### Architectural gaps to keep visible

1. Server/client is currently a plugin-level separation inside one process, not a separately runnable headless server or network protocol.
2. Terrain is generated and rendered once for a bounded area; no chunk lifecycle, edits, asynchronous generation, or remesh scheduling is present.
3. The existing touch system is a regression interaction for a demo cube, not a player movement/look control scheme.
4. No Android PackageManager bridge is implemented. The existence of JNI-related crates is not proof that `com.mojang.minecraftpe` can be discovered or its split APK assets read.
5. No resource parser, texture atlas, mod loader, script runtime, persistence, or networking layer exists.

## 4. PR #10 — separate branch evidence (not main)

PR #10 adds a renderer/input-independent AABB and kinematic physics module. At the time of this audit:
- PR state: open, Draft, not merged.
- Exact head: `9508963547cf576af12de8a27547f1517fe1b0f4`.
- CI Run `46683874687`, Job `142772340618`: success; all workflow steps completed.
- Host Rust tests: 32/32 passed according to the associated run evidence.
- Normal and Developer APK builds, package-ID checks, ARM64 native library checks, and APK signature verification passed.
- Artifact `rust-craft-android-apks`, ID `15505786750`, SHA-256 `4dce89f5178b1214c9a67527677163bac74a3dce146154ce9d01c80bbd481014`.
- No device test for player movement is claimed. The PR does not yet connect a visible player entity, camera, joystick, or tap interactions.

This work is not counted as implemented on `main` until it is merged after the normal review, device regression where applicable, and explicit user approval.

## 5. Research findings and decisions

### Starling / Horizon

Use as a research reference for Rust voxel rendering, chunk/mesh techniques, resource packs, and Android interaction patterns only. Starling is an Android port of Horizon, described as a Rust rewrite of Minecraft Java Edition 26.3. Its license stack (PolyForm Shield 1.0.0 plus Starling Additional Terms 1.0) needs a project-specific compatibility review before any code reuse. Do not copy code or assets as part of this project audit.

### SMAPI-Android-Launcher

Use as a research reference for Android launcher lifecycle, game/package discovery, runtime/file management, mod management, and diagnostics. It is a Stardew Valley + SMAPI launcher, not a Bedrock loader. Its GPL-3.0/.NET/Mono/Harmony game-specific implementation is not evidence of Bedrock APK asset access and must not be copied without a separate compatibility review.

### Bedrock APK access — unresolved platform research

The design proposal to inspect `com.mojang.minecraftpe`, `sourceDir`, and `splitSourceDirs` remains a hypothesis to test. Package visibility, installed package state, split delivery, access permissions, file-descriptor behavior, and resource layouts must be verified on Android 13. Do not build the resource loader around an unverified assumption that another app's APK is readable.

## 6. Recommended dependency order

1. Complete PR #10 review and device regression; only then decide whether to merge the physics core.
2. Integrate a visible player and deterministic movement/update schedule using the approved physics core.
3. Implement mobile movement input, camera look, and player interaction; validate ergonomics and lifecycle behavior on device.
4. Add chunk edit/rebuild lifecycle and bounded chunk streaming before scaling world size.
5. Research and prototype Android PackageManager discovery and read-only base/split APK access in an isolated experiment. No proprietary asset extraction into Git or APK.
6. Build a resource-pack parser and validation layer using documented/versioned fixtures; then add image decoding, memory budgets, atlas generation, and fallback textures.
7. Define content schemas and pack lifecycle before implementing `.mcpack` import and mod management.
8. Evaluate Rhai sandboxing only after capability boundaries, resource budgets, and deterministic APIs are specified.
9. Define authoritative server messages, tick/state model, and save format before LAN networking; online multiplayer follows LAN validation.

## 7. Decisions required before feature work

- [ ] Confirm a supported Minecraft Bedrock version/resource-pack format for compatibility tests.
- [ ] Prove package visibility and read access to base/split APK resources on the target Android 13 device.
- [ ] Establish a documented legal/provenance rule for every externally sourced resource.
- [ ] Choose memory limits and image/JSON/archive validation limits for runtime resource loading.
- [ ] Define world persistence and chunk lifecycle.
- [ ] Define player dimensions, movement units, simulation timestep, and touch-control mapping.
- [ ] Define mod schema versioning, load order, permissions, and script capabilities.
- [ ] Define the local-server API and multiplayer authority/protocol boundary.

## 8. Audit conclusion

The project is on the intended broad technical direction at the engine-foundation level, but the Android resource integration, player gameplay layer, mod ecosystem, and networking remain future work. The next development task should be selected from the dependency order above, not by treating the complete target architecture as already present.


## Post-PR #10 verification update — 2026-12-01

- PR #10 merged to `main` as `27036b1245cc273c1ca4b19b24ef6aacf7e7c6c1`.
- Pre-merge CI Run `46683874687`: 32/32 Rust tests passed; Normal and Developer APK builds and package/signature checks passed.
- User-confirmed Developer APK regression: 6/6 checks passed (launch, Grass/Dirt/Stone terrain, Green Cube, four-direction drag, no freeze/crash).
- Post-merge CI Run `46688746617` succeeded on the exact merge SHA. Artifact `15510532270`, SHA-256 `9f44809aa0732d91bedfa18b4a6e44fd676eef1a0847a56e3f847a191c0d4e94`.
- Current active work: Draft PR #11. Its initial commit is a design plan only; runtime Player integration remains unimplemented.


## Post-PR #11 and LeviLauncher review — 2026-12-01

### PR #11 status (separate from main)

- Active Draft PR: [#11](https://github.com/ustzyix/rust-craft-mobile/pull/11), branch `feat/phase-2-player-controller`.
- Exact latest head: `ed9de5fb561f7fde63dc7560c904c606d0c36803`.
- CI Run [`46691025167`](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46691025167), Job `142798146921`: success on the exact head; 34 Rust tests passed; both APKs built and package/signature checks passed. Artifact ID `15511605512`, SHA-256 `9a91a06b62ef6aba6621fbfab3e978a443c5de78acabad543fd6b1dfae833537`.
- Device validation is not yet recorded. Do not count this PR as merged implementation.
- Architecture issue: `simulate_player` is registered in `ServerPlugin` but directly reads local `ButtonInput<KeyCode>`. Refactor through a client-owned input collection and server-consumed command before claiming the input boundary is multiplayer-ready.
- Cargo currently emits unused-dependency warnings for `serde_json` and `zip`; review whether these are intentionally reserved for the upcoming resource pipeline.

### LeviLauncher-Android

- Reviewed upstream commit `971b6aa32c05fb4dfbad6e8c3971e7ef10b56973`.
- No evidence of Mojang Bedrock Engine source in the reviewed repository. Its useful areas are base/split APK inventory, AssetManager path setup, resource-pack lifecycle, version-specific cache preparation, and NBT/LevelDB world tools.
- Top-level Apache-2.0 does not replace the separate licenses/notices of bundled dependencies. No source code reuse is approved by this research.
- Detailed evidence and an Android 13 proof plan are in [LEVI_LAUNCHER_RESEARCH.md](LEVI_LAUNCHER_RESEARCH.md).

## Updated dependency order

1. Complete PR #11 device regression and correct the client-input-to-server-command boundary.
2. Implement mobile movement joystick, touch camera look, and jump input; preserve separate ownership of camera and authoritative physics.
3. Add player/world interaction and chunk edit/remesh lifecycle before expanding world size.
4. Run an isolated Android 13 PackageManager/base-split APK access experiment. Do not assume the paths are readable until proven on-device.
5. Build bounded resource parsing and atlas generation using original fallback assets.
6. Define pack schemas and import validation; then implement `.mcpack` management and sandboxed scripts.
7. Define persistence and compatibility fixtures before NBT/LevelDB world import/export.
8. Define the authoritative tick/message model before LAN multiplayer.


### Clarification: Mojang-namespaced Java source in LeviLauncher

A deeper source-tree check found Java source under `minecraft/src/main/java/com/mojang/minecraftpe/`, including `MainActivity.java`, platform abstractions, store interfaces, and package-source interfaces/stubs. This is Mojang-namespaced Android platform/integration code and should be acknowledged as such. It is not evidence that the native Bedrock game engine source is included. The provenance and reuse rights of these files were not established in this audit; do not copy or adapt them without separate source/license verification. Detailed paths are recorded in [LEVI_LAUNCHER_RESEARCH.md](LEVI_LAUNCHER_RESEARCH.md).


### PR #11 input-boundary refactor — latest branch snapshot

- Latest PR #11 head: `26f3be7076fceb14ec8e6e647d8f8ef981bb9b04` (Draft; exact-head CI passed).
- ClientPlugin now collects normalized keyboard intent into a frame-scoped `PlayerInput` resource; ServerPlugin consumes it without reading keyboard state. Server simulation updates PlayerBody only, while ClientPlugin synchronizes the render Transform and camera.
- The local resource is an in-process single-player bridge, not a network transport or a completed multiplayer protocol.
- Two compile errors were caught and fixed during refactoring: Query iteration needed mutable iteration and the Query binding itself needed `mut`. Latest Run `46695725771` now passes on the exact current head.


### Latest PR #11 CI evidence

- Run [`46695725771`](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46695725771), Job `142815044691`, succeeded on exact head `26f3be7076fceb14ec8e6e647d8f8ef981bb9b04`.
- 35/35 Rust tests passed; both APKs built and verified.
- Artifact ID `15513707472`, SHA-256 `33781e699d8b28b4af8e0f98f36060e9b0e7816c883c86dc3f1b34b3c48db33c`.
- Physical-device regression is still outstanding.


## External reference-project deep review — 2026-12-02

### SMAPI-Android-Launcher

- Reviewed master commit 85613ac84222ca57dcb6283cc7ebe88bc53ebe7a; repository license GPL-3.0.
- Source-level inspection covered Android manifest/build settings, PackageManager package discovery, base/split APK selection, AssemblyStore extraction, content-asset copying, clone-state cache, Harmony/Mono launch integration, ZIP mod installation, JSON editor, task progress, and log sharing.
- Transferable concepts: explicit package/split inventory, version-aware preparation, progress/status UX, manifest-based mod listing, structured JSON editing, local diagnostics and opt-in export.
- Non-transferable implementation: Stardew-specific package IDs/content paths, .NET AssemblyStore, custom Mono runtime, Harmony patching, MonoGame Activity hooks, and Stardew assembly rewriting.
- No code reuse approved. GPL-3.0 obligations require a separate compatibility review before any source reuse.
- Detailed record: [SMAPI_ANDROID_LAUNCHER_RESEARCH.md](SMAPI_ANDROID_LAUNCHER_RESEARCH.md).

### Starling / Horizon

- Reviewed starling commit 65af189eb16a2de92fb3e416c3fd3a0adf6b2fa7, its documentation, repository structure and license history.
- It is an Android port of Horizon, a Rust rewrite targeting Minecraft Java Edition 26.3; it is not a Bedrock engine or Bedrock resource-format implementation.
- Documentation provides useful design references for touch pointer ownership, resource-pack precedence/atomic reload, performance measurement, bounded diagnostics, deterministic world-generation tests, and mod capability boundaries.
- **Review limitation:** current CONTRIBUTING rules restrict reading source under PolyForm and other listed licenses. This review did not open implementation source; it is a documentation/architecture audit, not a source-level code audit.
- License history: last MIT baseline 97dd36553a67cbd7af3038603464f7725b9efaa0; later changes use PolyForm Shield 1.0.0 + Starling Additional Terms 1.0. No source reuse approved.
- Detailed record: [STARLING_RESEARCH.md](STARLING_RESEARCH.md).

### Cross-project adoption decisions

- [x] Keep the independent Rust + Bevy engine; do not transplant a game runtime.
- [x] Keep package discovery and resource access as an Android-only bridge, subject to target-device permission tests.
- [x] Adopt version/hash-aware cache design, staged preparation, atomic activation, progress reporting, and opt-in diagnostics as independent engineering requirements.
- [x] Keep our own Bedrock-inspired resource schema; Java Edition pack formats are not interchangeable.
- [x] Keep JSON + sandboxed Rhai; no Mono/Harmony, native .so mod loading, or copied mod APIs.
- [ ] Implement pointer-ID-aware joystick/look input and verify multitouch/focus-loss behavior on the Android 13 target device.
- [ ] Implement bounded resource parsing and atomic pack reload after package access and schema compatibility are proven.
