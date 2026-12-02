# Phase 3 — Resource Loader and Texture Atlas Plan

Status: PHASE 3B MANIFEST VALIDATOR AND PHASE 3C CPU RESOURCE PIPELINE MERGED — no Android SAF import, Bevy GPU activation, or proprietary asset access implemented.

Target platform: Android 13 / API 33, ARM64, Adreno 640, Vulkan. Engine: Rust + Bevy 0.15.

## 1. Goal and non-goals

Build an independently implemented, bounded resource pipeline that always starts with original procedural/checker fallback textures, can later validate app-owned resource packs, and can optionally read eligible resources from another installed package only when Android explicitly permits access and the user has the relevant rights. Logical block-face texture IDs map to runtime GPU resources. World simulation must not depend on Android, Bevy rendering, or a particular resource source.

This phase does not implement Bedrock game compatibility, extract or redistribute Mojang assets, modify/repackage the Minecraft APK, inject/load game libraries, execute pack scripts, or import arbitrary behavior packs. Package discovery is not equivalent to permission to read package contents.

## 2. Current baseline (verified on main after PR #21)

- voxel::BlockId is a stable u16 newtype; built-in IDs are AIR=0, GRASS=1, DIRT=2, STONE=3.
- mesh::MeshQuad carries a block ID and face normal, but no texture/material-face identifier.
- Greedy meshing merges equal block ID + normal faces into larger quads.
- render::build_bevy_mesh emits UVs from 0..quad width/height. These are tile-like repeated coordinates, not atlas-normalized UVs.
- Bevy mesh and material assets are currently created client-side for terrain/player rendering.
- `src/resources.rs` provides the platform-neutral bounded ResourceId parser and schema-v1 manifest validator (PR #13). PR #21 adds `src/resource_archive.rs`, `src/resource_image.rs`, and `src/resource_atlas.rs`: bounded ZIP/manifest validation, canonical PNG decoding of manifest-referenced images, and deterministic CPU atlas layout. These modules are not connected to Android storage or Bevy GPU assets.
- VoxelWorld and block simulation remain authoritative and independent from resource loading.

## 3. Proposed layers

### 3.1 Resource identity and definitions (platform-neutral Rust)
- ResourceId: validated namespaced logical identifier, e.g. rustcraft:block/grass_top.
- BlockDefinition: stable block ID, render class, collision/occlusion flags, and per-face texture references.
- TextureDefinition: logical ID, source-relative path, expected image role, optional declared dimensions.
- Built-in definitions are compiled/original data and always available.
- Unknown block IDs or missing texture references resolve to a visible fallback, never panic.
- BlockId must not depend on file paths, atlas coordinates, or Bevy handles.

### 3.2 Resource source abstraction
A narrow read-only interface should expose source identity and provenance, capability result (available, unavailable, permission denied, unsupported, malformed), bounded listing/lookup, and bounded streaming/read of one entry with declared and actual size checks.

Initial source order:
1. Built-in original fallback resources (mandatory).
2. App-owned imported pack directory (later milestone, scoped-storage/user-selected access).
3. Optional installed-package source only after Android proof tests pass.

The Android bridge should return metadata and an explicitly authorized file/descriptor capability. Do not bypass Android permission boundaries or use reflection/private APIs to force access. Do not log unrelated package data.

### 3.3 Validation and decoding
- Parse a versioned, project-owned JSON manifest; reject unknown required schema versions.
- Normalize archive paths; reject absolute paths, parent traversal, NUL, duplicate normalized paths, symlinks, and entries outside the pack root.
- Enforce limits before allocation: archive bytes, entry count, per-entry bytes, total uncompressed bytes, compression ratio, JSON depth/size, image dimensions/pixel count, and decode time where enforceable.
- Verify actual streamed bytes against declared limits; do not trust ZIP metadata alone.
- Decode supported raster formats into a known pixel format with checked dimensions.
- Treat malformed, unsupported, missing, or denied sources as structured errors and continue with fallback resources.
- No script execution in this phase.

### 3.4 Runtime texture mapping
Keep CPU-side metadata separate from GPU assets:
- CPU TextureCatalog: stable logical IDs, source provenance, dimensions, decoded pixel buffers, fallback mapping.
- AtlasLayout: deterministic tile placement, dimensions, padding/gutter, per-texture normalized bounds, generation/version.
- Client-only GpuTextureSet: Bevy image/material handles and atlas generation.
- Reload is staged: build and validate a complete candidate catalog/layout/GPU set, then swap at a frame boundary. Failed reload keeps the previous valid set.

### 3.5 Greedy mesh and atlas UV compatibility — required design spike
Current greedy quads encode UV coordinates in repeated tile units (0..width/height). A conventional atlas UV rectangle will sample neighboring atlas tiles when those coordinates wrap. Do not replace current UVs with naive atlas-normalized coordinates.

Evaluate two prototypes before choosing:
A. Texture-array layers, if target Bevy 0.15 / Android Vulkan supports the required material/shader layout reliably.
B. Atlas with per-quad tile-local UVs plus a custom shader mapping fract(tile_uv) into a per-face atlas rectangle with gutters and half-texel-safe bounds.

Acceptance: a greedy quad wider/taller than one tile repeats the same texture without bleeding into adjacent atlas entries; all six face orientations sample correctly; fallback works; Android Adreno/Vulkan shows no shader/pipeline errors.

Do not silently revert to one quad per block. Any temporary non-greedy diagnostic mode must be explicitly scoped as a test only.

## 4. Milestones and gates

### 3A — Android package capability proof (isolated device experiment)
- Query only com.mojang.minecraftpe using the platform's declared package visibility mechanism.
- Record installed/not-installed and minimal version/source metadata only.
- Check base/split path metadata and test platform-permitted read-only access without copying proprietary files.
- Test denied, missing, updated, split, and unsupported cases.
- If visibility/read access is denied, record the result and keep the optional source unavailable; do not bypass controls.
- No production resource loader depends on success of this experiment.

### 3B — Platform-neutral resource model and manifest validator
**Status: COMPLETE — PR #13 merged to main**
- Define project-owned schema and error taxonomy.
- Add bounded parsing and adversarial tests.
- Add original tiny fixtures only; no copyrighted assets.
- Keep Android/JNI and GPU dependencies out of parser tests.
- Implemented in `src/resources.rs`: namespaced ResourceId validation, strict schema-v1 manifest parsing, byte/count/path limits, duplicate detection, and malformed/adversarial input tests.
- Exact-head CI Run `46715852602` passed on commit `63c29f2061e915c6af9806b2f0d04bf365afc43b`; user device smoke test passed. Merged to `main` as `d9831e85545bfa52263fb1bb041e0f2c5289317e`.

### 3C — Bounded CPU resource pipeline
**Status: MERGED — CPU IMPLEMENTATION CI VERIFIED; TARGET-DEVICE RESOURCE TESTS AND GPU STRATEGY PENDING**

- [x] PR #21 merged as `e5e3d9d0ba4b9c1cdf6aa4d3771970505ee881f8`; exact-head CI Run `46793356294` passed 71/71 Rust tests and both ARM64 APK variants.
- [x] Post-merge Main CI Run `46794867164` passed on the exact merge commit; both Normal and Developer APKs built and passed package/ABI/signature verification.
- [x] `src/resource_archive.rs`: in-memory ZIP inspection, normalized-path and duplicate rejection, symlink rejection, manifest validation, and bounded streaming; no extraction to disk.
- [x] `src/resource_image.rs`: one canonical PNG decoder and manifest-referenced image loading path; no duplicate decoder.
- [x] `src/resource_atlas.rs`: deterministic shelf packing, two-pixel edge-extruded gutters, bounds checks, and CPU reference for fragment-stage repeated tile UV mapping.
- [x] Decoder limits: 4 MiB PNG input, 512×512 maximum dimensions, 1 MiB decoded RGBA8 per image, 16 MiB aggregate decoded textures.
- [x] Archive limits: 32 MiB compressed archive, 2,048 entries, 8 MiB per uncompressed entry, 64 MiB aggregate uncompressed data.
- [x] Atlas limits: 512 textures, 1024×2048 maximum dimensions, 2-pixel gutters, bounded RGBA allocation.
- [ ] Test atlas creation with original synthetic fixture packs on the target Android device and record peak memory / frame-time evidence.
- [ ] Complete texture-array versus custom-atlas shader spike; validate shader compilation, all six face orientations, greedy-quad repetition, filtering, and adjacent-tile bleed on Adreno/Vulkan.


### 3D — Client GPU integration
- Add client-owned GPU resource handles and block-face material selection.
- Preserve server/client ownership boundary.
- Stage atlas reload and atomically swap only after successful build.
- Add shader/material fallback and diagnostics.

### 3E — End-to-end device validation
- Verify no-Minecraft startup and fallback rendering.
- Verify all block face mappings and atlas tile repetition on greedy quads.
- Verify malformed/missing/denied resource source does not crash or block startup.
- Record exact commit, CI run, APK artifact digest, and device result.

## 5. Security, privacy, and performance limits

Before implementation, define conservative defaults for maximum pack/archive size and entry count, compressed and uncompressed entry size and compression ratio, JSON bytes/depth/nodes, image width/height/pixels/decoded memory, atlas dimensions/GPU memory, source file count, and reload duration.

All limits must remain within hard upper bounds. Parsing must be streaming or bounded before allocation where possible. Avoid logging full paths from unrelated packages or user content. Do not persist copied third-party resources in app-private caches unless access, rights, and retention behavior have been established.

## 6. Testing matrix

| Area | Required tests |
|---|---|
| IDs/schema | valid IDs, invalid separators, unknown schema, duplicate IDs, missing references |
| ZIP safety | traversal, absolute path, duplicate normalized path, corrupt/truncated entry, oversized entry, high compression ratio |
| JSON | oversized, deep nesting, malformed JSON, unknown required fields |
| Image | unsupported format, invalid header, zero dimensions, oversized dimensions/pixels, decode failure |
| Atlas | deterministic layout, gutters, bounds, capacity overflow, duplicate texture IDs |
| Greedy UV | multi-tile quad repetition, all six normals, no adjacent tile bleed |
| Fallback | missing texture, missing pack, denied package access, unsupported format |
| Lifecycle | failed reload preserves previous catalog; successful reload swaps atomically |
| Android | ARM64 build, Vulkan shader/pipeline validation, memory and frame-time smoke test |

## 7. Decisions intentionally deferred

Exact supported Bedrock version and pack compatibility; whether package access is available on target Android; texture-array versus custom atlas shader; final decoder crate and format support; pack import UX/cache format; behavior pack execution and scripting. These decisions require evidence from the relevant spike.

## 8. Completion criteria

Phase 3 is not complete until no-source fallback works, bounded resource validation is tested, atlas sampling preserves greedy tile repetition, client/server ownership remains intact, Android ARM64 CI passes, and the target device validates the final exact-head APK. Package access success is not required; safe graceful unavailability is.


## Consolidated CPU resource pipeline prototype — Draft PR work

The bounded ZIP/manifest/PNG path and CPU atlas layout are now merged to main in PR #21, with one canonical PNG decoder.

- `resource_archive.rs`: bounded in-memory ZIP inspection and manifest path validation; no filesystem extraction.
- `resource_image.rs`: the single bounded PNG decoder and resource-pack image loading path.
- `resource_atlas.rs`: deterministic CPU atlas packing consumes the shared `resource_image::DecodedTexture`; it does not contain a second PNG decoder.
- Decoder limits remain centralized: 4 MiB compressed PNG, 512×512 dimensions, 1 MiB decoded per image, and 16 MiB aggregate decoded texture data.
- Atlas limits remain separate: 512 textures, 1024×2048 atlas dimensions, 2-pixel edge-extruded gutters, and bounded RGBA allocation.
- No Android SAF bridge, filesystem extraction, Bevy GPU activation, or Minecraft proprietary assets are included.
- PR #21 is merged. Exact-head CI and post-merge Main CI both passed; target-device resource tests and GPU activation remain outstanding.
