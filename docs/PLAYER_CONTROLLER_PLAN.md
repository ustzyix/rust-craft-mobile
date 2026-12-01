# Player Controller Implementation Plan

Status: Draft implementation in PR #11. Player spawn, server-side physics simulation, keyboard debug movement, and client camera follow are implemented; mobile touch controls remain a separate milestone.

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
3. Add a server-side movement input resource/command. Convert normalized intent into world-space horizontal velocity with a documented speed cap.
4. Advance movement from a fixed or bounded timestep; keep gravity, jump gating, and collision in the existing physics module.
5. Add tests for safe spawn, blocked spawn fallback, movement normalization, jump edge handling, and stable grounded behavior.

### Slice B — Camera

1. Replace the static overview camera with a player-follow camera rig.
2. Keep camera transforms client-owned; do not let camera systems mutate Player physics or world blocks.
3. Start with a conservative third-person follow offset for device validation. First-person mode and camera-look gestures are separate follow-up work.
4. Preserve the Green DemoCube temporarily as a visible regression marker.

### Slice C — Mobile input (separate follow-up if needed)

1. Left-side virtual joystick controls horizontal movement.
2. Right-side touch drag controls camera yaw/pitch with pitch clamping.
3. Jump is an explicit press edge, not a held-state repeated jump.
4. Define touch ownership so one finger cannot simultaneously drive movement and camera.
5. Validate on the Android 13 / Adreno target device.

## Constraints

- Server-authoritative world and physics; client-owned input presentation, camera, and UI.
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
- Physical-device Developer APK regression is recorded before merge.
