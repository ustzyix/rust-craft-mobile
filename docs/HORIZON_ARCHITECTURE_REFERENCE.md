# External Architecture Reference — Horizon (Minecraft-rust)

Review date: 2026-12-02  
Reference supplied by project owner: https://github.com/tr4m0ryp/Minecraft-rust  
Project repository: `ustzyix/rust-craft-mobile`

## 1. Executive assessment

Horizon is a valuable architecture and engineering-process reference for Rust Craft Mobile. It is **not** a Bedrock Edition implementation and must not be treated as a source of Bedrock gameplay, resource-pack, world-generation, or network compatibility rules.

The linked repository's README describes a Rust rewrite targeting Minecraft: Java Edition 26.3. Its build instructions point developers to `horizon-rust/horizon` as the source repository and require a locally owned Java Edition installation for preparing game-derived resources. Before pinning source files or commits for future detailed study, confirm the relationship and exact revision of the supplied repository versus that upstream source.

References:
- [Submitted repository README](https://github.com/tr4m0ryp/Minecraft-rust)
- [Horizon architecture index](https://github.com/horizon-rust/horizon/blob/main/docs/architecture.md)
- [Horizon developer architecture map](https://github.com/horizon-rust/horizon/blob/main/AGENTS.md)

## 2. What the reference demonstrates

### 2.1 Explicit subsystem boundaries

Horizon documents separate areas for world generation, world data/simulation, client rendering, input, and platform-facing features. The renderer itself has identifiable areas for graphics, upload, timing, chunk streaming, meshing, and visibility/culling.

**Transferable lesson:** keep Rust Craft's authoritative world state and voxel rules independent from Bevy render assets, GPU handles, Android storage, and input devices. The existing ServerPlugin / ClientPlugin split is a useful foundation; future resource and rendering code should preserve that boundary.

Do not copy Horizon's Java-specific subsystem behavior. Reuse the separation principle only.

### 2.2 Differential tests as a first-class engineering method

The submitted README reports 281 differential harnesses and explicitly qualifies its 100% subsystem score as 100% of behavior covered by those harnesses, not proof that every game feature is complete. The same README reports 833 remaining player-visible gaps at the time of its audit.

**Transferable lesson:** Rust Craft should report separately:
- unit/integration test pass rate;
- tested behavior coverage;
- unimplemented feature count;
- compatibility parity against a defined Bedrock reference version (only when a lawful, reproducible oracle and fixtures exist).

A green test suite must never be presented as complete Bedrock compatibility.

Reference: [Horizon README and parity status](https://github.com/tr4m0ryp/Minecraft-rust).

### 2.3 Reproducible graphics measurements

Horizon documents a graphics benchmark that controls the scene, camera path, settings, warm-up, frame count, and repeats. Its graphics documentation reports GPU frame-time distributions (including average, p50, p95 and maximum) where timestamp queries are available, alongside CPU/render-call timing and draw information.

**Transferable lesson:** Rust Craft's Atlas-versus-Array comparison must use the same device, scene, mesh, texture set, resolution, camera path, warm-up, and frame count. Report distributions and repeat runs, not a single FPS observation.

References:
- [Horizon graphics methodology](https://github.com/horizon-rust/horizon/blob/main/docs/graphics.md)
- [Horizon benchmark methodology](https://github.com/tr4m0ryp/Minecraft-rust/blob/main/docs/benchmark.md)

### 2.4 Shader and rendering documentation

Horizon documents its own WGSL shader interface and graphics settings. This is useful as a model for documenting shader inputs, resource bindings, supported stages, validation rules, and compatibility limits.

**Transferable lesson:** Rust Craft should document the exact Bevy 0.15 / wgpu binding layout, texture formats, sampler behavior, array-layer limits, fallback path, and validation evidence beside each GPU prototype.

Reference: [Horizon shader documentation](https://github.com/horizon-rust/horizon/blob/main/docs/shaders.md).

## 3. What must not be copied

| Horizon-specific area | Rust Craft treatment |
|---|---|
| Java Edition 26.3 block/entity behavior | Do not copy; define Bedrock target behavior separately |
| Java world generation and random-number semantics | Do not assume parity with Bedrock |
| Java protocol and save formats | Do not use as Bedrock protocol/save specifications |
| Java resource-pack formats and reload behavior | Do not treat as Bedrock pack compatibility |
| Desktop graphics assumptions | Revalidate on Android 13 / Adreno 640 / Vulkan |
| Horizon-specific renderer internals | Study as design examples; do not transplant without API, license, and platform review |

The current Rust Craft roadmap describes a Minecraft-like Android voxel sandbox and explicitly defers Bedrock compatibility details. Therefore, "Bedrock-oriented target" is a project direction, not a verified compatibility claim yet. A supported Bedrock version and compatibility scope must be specified before claiming Bedrock parity.

## 4. Application to Rust Craft's current renderer decision

Current verified Rust Craft baseline on `main`:
- Bevy 0.15, Android ARM64, Vulkan on the target device.
- Greedy chunk meshes emit repeated tile UV coordinates from 0..quad width/height.
- `CpuTextureAtlas` uses deterministic shelf packing, 1024-pixel width, a power-of-two used height, and two-pixel edge-extruded gutters.
- `AtlasRegion` stores the interior rectangle; `map_fragment_tile_uv` is the CPU reference for repeated fragment-stage UV mapping.
- The GPU diagnostic PR compares synthetic atlas sampling with 2D texture-array sampling. It has target-device visual evidence, but it does not yet feed the production `CpuTextureAtlas` output into the GPU material.
- No reliable Atlas-versus-Array GPU timing or peak-memory comparison has been recorded.

### Required next gates

1. **Production-parity fixture:** build a small, project-owned synthetic texture catalog, run it through the actual `CpuTextureAtlas::build`, and upload the resulting pixels and real `AtlasRegion` values to the diagnostic material.
2. **Array control fixture:** derive matching 2D-array layers from the same decoded source textures, without changing source pixels.
3. **Greedy UV parity:** use the same repeated UV coordinates produced by `build_bevy_mesh`; include quads wider and taller than one tile and all six face orientations.
4. **Sampling stress:** test nearest/linear filtering, minification/magnification, and mipmaps only where the chosen Bevy/wgpu texture setup supports them. Record unsupported cases rather than silently skipping them.
5. **Device capability report:** record adapter/backend, maximum 2D texture dimension, maximum array layers, relevant format/filter support, and validation errors on the target Android device.
6. **Fair benchmark:** same scene and device; warm-up; repeated fixed-length runs; CPU frame time and GPU time where timestamp queries are supported; report median/p95 and variability.
7. **Memory accounting:** report decoded CPU texture bytes, atlas/array upload bytes, staging/upload peak where measurable, and retained GPU resource estimates separately.
8. **Architecture decision record:** choose Atlas, Array, or a hybrid only after correctness, device limits, memory, and timing evidence are reviewed together.

No production renderer change is justified by the current visual diagnostic alone.

## 5. Corrections and evidence discipline

The earlier discussion mentioned specific Horizon implementation details such as a particular Texture Array policy, a 256 MiB array budget, and a 24-byte terrain vertex. Those details are **not accepted as verified evidence in this review**. They must be tied to an exact source file and commit, then checked against the current upstream source before influencing Rust Craft's design.

The verified reference points in this document are limited to the linked README, architecture index, developer architecture map, graphics/benchmark documentation, and shader documentation.

## 6. License and asset boundary

The submitted README says Horizon's original project work is MIT-licensed, while Minecraft code/assets remain governed separately by Mojang/Microsoft terms. Any future code reuse requires checking the exact source repository, commit, file-level notices, and dependency licenses. Do not copy, extract, commit, or redistribute proprietary Minecraft assets. Rust Craft's fixtures for this work remain original synthetic assets or user-owned assets with suitable rights.

## 7. Decision

**Adopt Horizon as an external architecture and validation-process reference, not as a Bedrock implementation or a production renderer blueprint.**

Keep the current CPU Atlas as the correctness reference and the isolated GPU diagnostic as an experiment. The next implementation milestone is the production-parity fixture; no Atlas/Array winner is selected yet.
