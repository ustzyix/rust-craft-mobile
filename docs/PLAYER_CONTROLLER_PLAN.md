# Player Controller Implementation Plan

Status: Implemented in Draft PR #11; latest exact-head CI passed. Player spawn, authoritative KinematicBody simulation, client-owned keyboard/touch collection, client-side visual synchronization, camera follow, joystick, look drag, and jump controls are implemented. Developer APK physical-device baseline passed 4/4 and mobile-control regression passed all reported checks on 2026-12-02. The input-boundary refactor moves camera-relative conversion into the client and passes world-space movement intent to ServerPlugin. Final device smoke test on the latest APK passed on 2026-12-02; final review and explicit merge authorization remain.

## Goal

Connect the already-merged AABB/KinematicBody physics core to a real in-world Player and camera. The current Green DemoCube remains a temporary regression marker; it is not the player and should not be treated as terrain control.

## Current baseline

- Main commit at branch creation: `ede2e37c653442076d257f1c484e07e650bb734d`
- Physics API: `physics::Aabb`, `physics::KinematicBody`, `physics::move_and_collide`
- World ownership: `ServerPlugin` owns `VoxelWorld` and `TerrainGenerator`.
- Rendering and camera ownership: `ClientPlugin`.
- Terrain surface is generated deterministically by `TerrainGenerator::surface_height(x, z)`.

## Planned implementation slices

### Slice A — Player simulation

1. Add a Player component wrapping `KinematicBody` and a stable player identifier.
2. Spawn the player at a known safe column near the center of the generated area. Derive Y from the terrain surface and validate the body AABB against the authoritative world before accepting the spawn.
3. [x] Add a frame-scoped PlayerInput bridge: ClientPlugin collects and normalizes keyboard intent; ServerPlugin consumes the intent without reading device input. A future network transport can replace this local resource with validated commands.
4. Advance movement from a fixed or bounded timestep; keep gravity, jump gating, and collision in the existing physics module.
5. Add tests for safe spawn, blocked spawn fallback, movement normalization, jump edge handling, and stable grounded behavior.

### Slice B — Camera

1. Replace the static overview camera with a player-follow camera rig.
2. [x] Keep camera transforms client-owned; authoritative PlayerBody simulation is separate from client Transform synchronization. Do not let camera systems mutate Player physics or world blocks.
3. Start with a conservative third-person follow offset for device validation. First-person mode remains separate follow-up work; third-person camera-look gestures are implemented in Slice C.
4. Preserve the Green DemoCube temporarily as a visible regression marker.

### Slice C — Mobile input (implemented; device regression and latest-APK smoke test passed)

1. [x] Left-side virtual joystick with clamped normalized movement intent.
2. [x] Right-side touch drag controls camera yaw/pitch; pitch is clamped.
3. [x] Jump is edge-triggered on a newly pressed touch or Space key.
4. [x] Touch ownership is assigned once from the finger's start zone; one touch ID cannot drive movement and camera at the same time. Active IDs are cleared on release/cancel.
5. [x] Camera-relative movement maps joystick/keyboard intent into world-space X/Z.
6. [x] Visible joystick pad/knob and labeled Jump control are rendered in the UI.
7. [x] Validate on the Android 13 / Adreno target device, including simultaneous movement + look + jump and release/cancel behavior (all reported checks passed on 2026-12-02).

The current joystick uses a dynamic touch origin within the lower-left movement zone. Right-side touches are reserved for camera look except the lower-right Jump zone.

Device baseline gate (2026-12-02): Developer APK passed 4/4 checks: Player visible on terrain; gravity and landing; Terrain and Green Cube remain visible; no freeze or force-close. This validates the spawn/presentation/landing baseline only, not player walking, jump input, or touch controls.

## Constraints

- Server-authoritative world and physics; client-owned input collection, camera, visual Transform synchronization, and UI. Client converts camera-relative movement into a world-space PlayerInput command; simulate_player consumes only PlayerInput and authoritative world state. The current PlayerInput Resource is an in-process single-player bridge, not a network protocol.
- No entity-per-block rendering.
- No modification or repackaging of the installed Minecraft APK.
- No copyrighted assets committed to the repository.
- Do not claim a feature is complete until CI and physical-device evidence exist.
- Keep implementation on this feature branch and this PR Draft until review, CI, and device validation are complete.

## Acceptance criteria

- Player spawns above terrain without intersecting a solid voxel.
- Player falls under gravity, lands, walks, jumps, and collides with walls/floors/ceilings.
- Camera follows the Player while the terrain remains visible.
- Existing regression marker remains visible until replacement behavior is device-verified.
- Rust tests pass and both Normal and Developer APKs build and verify.
- [x] Physical-device Developer APK regression for visibility, gravity/landing, terrain/Green Cube retention, and app stability (4/4, 2026-12-02).
- [x] Physical-device Developer APK regression for walking, jump input, joystick ownership, multitouch, jump, release behavior, and corrected camera look in both axes passed on 2026-12-02.
- [x] Final smoke test using the latest Developer APK artifact `15523280866`: user confirmed all functions operate normally on 2026-12-02.


## Mobile input CI evidence

- CI Run: [46703065502](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46703065502)
- Tested commit: `3bd0d8473cf7751811328024a13fff4662bc3b4b`
- Rust unit tests: 38 passed, 0 failed.
- Normal APK: `com.ustzyix.rustcraft`; Developer APK: `com.ustzyix.rustcraft.dev`.
- Both APKs built and package/signature checks passed (APK Signature Scheme v2 and v3).
- Artifact ID: `15515129607`; SHA-256: `517cf510eb642804d87ea1cfe8db40c4f3374a26b93b08ee734f8c4fb994036c`.
- Follow-up CI on the corrected camera code passed in Run `46708764196` (commit `667c89369a12da490071ca7435c95d48d61803c2`). The final server/client rendering-ownership cleanup is recorded below and passed exact-head CI Run [46712753046](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46712753046). Its new Developer APK is awaiting a short physical-device smoke test.


## Mobile touch device regression — 2026-12-02

- Joystick and Jump UI visible: PASS.
- Joystick movement in all four directions: PASS.
- Simultaneous movement and camera look with two fingers: PASS.
- Jump input: PASS.
- Releasing touch stops movement/control: PASS.
- App stability (no freeze or force-close): PASS.
- Camera look after correction: PASS. The user retested and confirmed that finger drag direction now matches camera movement on both horizontal and vertical axes.
- Follow-up fix: route touch deltas through `apply_camera_look_delta`, invert the yaw/pitch delta signs to match the finger's screen movement, and add a unit test for all four drag directions.
- Latest correction commit: `6d4a940a25ccf5414f7dc33695c53dd02515f266`.
- Corrected camera look device retest: PASS. Latest PR-head CI: [Run 46708764196](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46708764196), commit `667c89369a12da490071ca7435c95d48d61803c2`, conclusion success. Android APK artifact ID: `15520172044`.
- All currently defined PR #11 physical-device acceptance checks have passed. The latest-APK smoke test is also confirmed normal. PR #11 remains Draft pending final review and explicit merge authorization.


## Corrected camera look and final mobile-control verification

- User confirmed corrected horizontal and vertical camera drag directions: PASS.
- Corrected code commit: `6d4a940a25ccf5414f7dc33695c53dd02515f266`.
- Current PR head also includes this documentation update: `667c89369a12da490071ca7435c95d48d61803c2`.
- Latest PR-head CI: [46708764196](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46708764196) — SUCCESS.
- Android APK artifact: [15520172044](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46708764196/artifacts/15520172044).
- All defined mobile-control physical-device checks are now recorded as passed. PR #11 remains Draft; no merge has been performed.


## Client/server input boundary review

- Review identified that `simulate_player` read `TouchControlState.camera_yaw` directly, coupling authoritative simulation to a client-only resource.
- Refactor commit: `a1710768e776ee7b0df79eb70e43a17dc2d8ce17`.
- Client now converts local joystick/keyboard axes into world-space `PlayerInput.world_movement` using camera yaw.
- `simulate_player` now reads only `Time`, `PlayerInput`, `VoxelWorld`, and `PlayerBody`; it no longer reads `TouchControlState` or camera state.
- Added a unit test for camera-relative-to-world-space conversion.
- Follow-up cleanup commit: `fb571e4a3be7f1c2a5e9636e48b4ad5ddf327191`; the server simulation query now selects `PlayerBody` directly and no longer depends on the client-owned `PlayerVisual` marker.
- Final rendering-ownership review found that `spawn_player` still created `Mesh3d`/`MeshMaterial3d` and attached `PlayerVisual` inside `ServerPlugin`. Commit `1fe7d9c87143ac286649476f9b6ead5fa01b065a` moves that work to client-owned `spawn_player_visual`; `ServerPlugin::spawn_player` now creates only `PlayerBody`.
- Exact-head CI Run [46712753046](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46712753046) passed: 40 Rust tests, Normal and Developer ARM64 APK builds, and package/signature verification (v2/v3). Developer APK artifact ID `15523807320`; SHA-256 `9d03209b4c93794ab9ee02a7c7aa39f14ec88ba0b39ff95081d719c792e838ba`.
- Because this follow-up changes where the Player render components are attached during startup, the new Developer APK still needs a brief device smoke test before final readiness.
- Exact-head CI Run [46710564323](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46710564323) passed on PR head `1d81f13f66cc77734e536666afa0cc49cc239cbf`: 40 Rust tests passed, both APKs built and verified. Artifact ID `15523280866`; SHA-256 `f3a517088ccba053378d51fba1ab892ba8f05a1323ff5f8bb620e13285038bef`.
- This CI validates the input-boundary cleanup and PR documentation head. The user installed the resulting Developer APK and confirmed on 2026-12-02: normal operation, no reported issue. This completes the final latest-APK smoke test.
- PR #11 remains Draft; no merge or Production change has been performed.


## Final latest-APK smoke test — 2026-12-02

- Artifact tested: Developer APK from CI Run `46710564323`, artifact ID `15523280866`.
- User result: “ปกติทุกอย่าง” — all functions operated normally; no issue reported.
- This confirms the final smoke test on the latest APK after the client/server input-boundary refactor.
- Physical-device acceptance: PASS.
- PR #11 remains Draft and unmerged pending final code review and explicit user approval.


## Final Developer APK device smoke test — 2026-12-02
- User installed and tested Developer APK artifact `15523437857` from exact-head CI Run [46713120785](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46713120785), built from commit `f4dd2ea8b506d8f14fe5cd9711ab192418dd8b8f`.
- User confirmed: “ปกติ” (normal).
- This confirms the final server/client rendering-ownership refactor did not introduce a reported device regression. The previously recorded movement, look, jump, multitouch, release, and stability checks remain accepted from the earlier device run; this latest confirmation is specifically for the new APK smoke test.
- PR #11 remains Draft pending final merge authorization. No production/main application code was merged.
