# Phase 3 — Resource Loader and Texture Atlas Plan

Status: ARCHITECTURE PLAN; PHASE 3B MANIFEST VALIDATOR MERGED — no runtime image decoder, atlas builder, runtime loader, or proprietary asset access implemented.

Target platform: Android 13 / API 33, ARM64, Adreno 640, Vulkan. Engine: Rust + Bevy 0.15.

## 1. Goal and non-goals

Build an independently implemented, bounded resource pipeline that always starts with original procedural/checker fallback textures, can later validate app-owned resource packs, and can optionally read eligible resources from another installed package only when Android explicitly permits access and the user has the relevant rights. Logical block-face texture IDs map to runtime GPU resources. World simulation must not depend on Android, Bevy rendering, or a particular resource source.

This phase does not implement Bedrock game compatibility, extract or redistribute Mojang assets, modify/repackage the Minecraft APK, inject/load game libraries, execute pack scripts, or import arbitrary behavior packs. Package discovery is not equivalent to permission to read package contents.

## 2. Current baseline (PR #13 merged; PR #14 CPU prototype validated)

- voxel::BlockId is a stable u16 newtype; built-in IDs are AIR=0, GRASS=1, DIRT=2, STONE=3.
- mesh::MeshQuad carries a block ID and face normal, but no texture/material-face identifier.
- Greedy meshing merges equal block ID + normal faces into larger quads.
- render::build_bevy_mesh emits UVs from 0..quad width/height. These are tile-like repeated coordinates, not atlas-normalized UVs.
- Bevy mesh and material assets are currently created client-side for terrain/player rendering.
- `src/resources.rs` provides the platform-neutral, bounded ResourceId parser and schema-v1 manifest validator (PR #13 merged to `main`). PR #14 adds a CPU-only PNG decoder, deterministic atlas builder, and fragment-stage UV reference on its Draft branch; no GPU renderer integration exists yet.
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

### 3C — Image decode and atlas-layout prototype
**Status: IMPLEMENTED ON FEATURE BRANCH — BASELINE CI PASSED; HARDENING CI AND DEVICE VALIDATION PENDING**
- Added a CPU-only PNG decoder prototype in `src/resource_prototype.rs`, using the `image` crate with PNG-only features. No filesystem, Android, JNI, Bevy GPU, or third-party package access is involved.
- Decoder limits: 4 MiB compressed input, PNG IHDR dimension preflight capped at 512×512, 1 MiB decoded RGBA8 per image, and 16 MiB aggregate decoded image data during atlas assembly. RGBA conversion consumes the decoded image buffer where possible to avoid an unnecessary full-image clone. Invalid signature, malformed data, or limit violations return typed errors.
- The atlas builder independently revalidates dimensions and byte lengths, so callers cannot bypass decoder limits by constructing `DecodedTexture` values directly. UV mapping rejects non-finite coordinates and out-of-atlas regions.
- Added deterministic shelf atlas packing sorted by `ResourceId`, two-pixel edge-extruded gutters, duplicate-ID and malformed-buffer checks, bounded texture count, 1024×2048 maximum atlas dimensions, and an 8 MiB maximum RGBA atlas allocation.
- Added a CPU reference for per-fragment tile-local UV mapping: apply `fract`/`rem_euclid` after interpolation, then clamp sampling to interior texel centers. Integer and negative coordinates repeat consistently. This helper is not a substitute for a fragment shader; mapping only mesh vertices would collapse repeated tile coordinates and is explicitly not accepted. The prototype does not change greedy mesh generation or the live renderer.
- Tests cover PNG decode, invalid/oversized/truncated input, deterministic packing, gutters, repeat UV mapping, duplicate IDs, and invalid pixel buffers.
- Baseline exact-head CI Run `46723689749` passed on `2e6a4a3f45054fc58ac31316ae31324dbd1e7367`: 57 Rust tests passed, Normal and Developer APKs built, and APK verification succeeded. Artifact `15528376075`, SHA-256 `4da625dc73966a4d3ac53c3e32fa406afca4f6faabc65cdb7cb2bcdc27f81606`. Subsequent atlas-boundary/UV hardening is on a newer commit and requires its own exact-head CI.
- This remains a CPU layout/sampling prototype only. It does not yet prove shader compilation, Vulkan texture-array support, upload cost, or Adreno 640 filtering behavior. Texture-array versus custom-atlas shader remains an evidence-gated decision; do not select either for production until the GPU spike and device test pass.

### 3D — Client GPU integration
- Add client-owned GPU resource handles and block-face material selection only after the strategy spike is reviewed and a target-device-compatible approach is evidenced.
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
