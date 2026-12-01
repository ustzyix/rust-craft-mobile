# Phase 3C — Bevy GPU Runtime Diagnostic Plan

Status: DESIGN GATE — no production renderer strategy selected  
Base: `main` at `972fcdd0ec6f6fbc85f3568ea516e69862c30875`  
Related evidence: PR #14 (CPU PNG/atlas prototype, Draft); PR #16 (WGSL/Naga strategy spike, Draft)

## 1. Purpose

Build a separately identifiable Developer diagnostic APK that executes both candidate sampling paths inside the project's actual Bevy 0.15 renderer on the target Android device. The diagnostic must compare:

- a 2D atlas with per-material atlas rectangle data and fragment-stage tile wrapping;
- a 2D texture array with a per-material layer index and fragment-stage tile wrapping.

This is an experiment, not a production renderer change. It must not replace the current terrain renderer or alter gameplay controls, physics, world generation, or the normal/Developer APK behavior.

## 2. Bevy 0.15 feasibility evidence

The official Bevy v0.15.3 examples establish the intended integration surface:

- `examples/shader/shader_material.rs`: `MaterialPlugin<T>`, `AsBindGroup`, custom `Material::fragment_shader`, and `MeshMaterial3d<T>`.
- `examples/shader/array_texture.rs`: `#[texture(binding, dimension = "2d_array")]`, `Image::reinterpret_stacked_2d_as_array`, and a custom fragment shader sampling `texture_2d_array<f32>`.

These examples establish API patterns only. They do not prove that this project's custom material pipelines compile or execute on its Android/Vulkan target.

## 3. Diagnostic packaging and isolation

- Add a dedicated Cargo feature, `gpu-strategy-diagnostic`.
- Add a third APK build to CI with its own package ID, `com.ustzyix.rustcraft.gpu`, and APK name, `rust-craft-gpu-diagnostic`.
- Keep the existing Normal APK and Developer APK build commands and package IDs unchanged.
- Enable the diagnostic scene only when the dedicated feature is compiled.
- Do not enable the diagnostic feature in the Normal or standard Developer APK.
- Keep the diagnostic code and shaders separate from `src/render.rs` and the production terrain material path.
- No external or proprietary textures: generate all test pixels in memory.

## 4. Scene and test fixture

Generate deterministic, high-contrast synthetic texture data at runtime. Each tile must contain distinguishable edge and corner colors/patterns so filtering and neighboring-region bleed are visible.

The diagnostic scene must include:

1. One atlas-sampled test mesh.
2. One texture-array-sampled test mesh.
3. Matched geometry, UVs, camera, lighting assumptions, and texture source pixels for both alternatives.
4. A greedy-style rectangular face whose tile-space UV range repeats across more than one tile in both dimensions.
5. All six face orientations (+X, -X, +Y, -Y, +Z, -Z).
6. A visible label or legend identifying Atlas and Texture Array without depending on a screenshot interpretation alone.
7. A startup status record identifying the active renderer/backend and diagnostic mode where Bevy exposes those values.

Use the same source tile content for both paths. The atlas must use gutters and pixel-center-safe bounds. The array must use equal-sized layers and the same sampling policy. UV wrapping must occur in the fragment shader, not by replacing repeated UVs with atlas-normalized vertex coordinates.

## 5. Required shader behavior

### Atlas

- Bind a 2D atlas texture and a normalized rectangle for the selected tile.
- Compute tile-local coordinates with `fract(tile_uv)`.
- Map into the rectangle's interior bounds, excluding gutter pixels.
- Keep rectangle bounds and uniform layout explicit and tested.
- Reject or avoid non-finite UV inputs in CPU-side fixture construction.

### Texture array

- Bind a 2D array texture and an integer layer.
- Compute tile-local coordinates with `fract(tile_uv)`.
- Sample the selected layer with the same sampler policy as the atlas.
- Verify layer count and source dimensions before creating the array view.

## 6. Test matrix

| Test | Required evidence |
|---|---|
| Material pipeline creation | Both custom Bevy material pipelines compile without validation errors |
| Atlas sample | Correct tile appears; no neighboring tile colors bleed into the sample |
| Array sample | Correct layer appears; no cross-layer sampling |
| Greedy repeat | Texture repeats across width > 1 and height > 1 |
| Negative/boundary UV | Negative values and integer boundaries repeat consistently |
| Face orientation | All six face orientations show expected texture orientation and coverage |
| Filtering | Atlas gutters and texture-array edges remain visually stable under camera movement |
| Runtime stability | No shader, bind-group, device-loss, or app-crash errors during the test |
| Performance | Record approximate GPU upload/initialization time, frame-time observations, and memory estimates; do not claim benchmark-grade measurements without instrumentation |

## 7. Target-device validation

Target: Xiaomi M2102J20SG, Android 13/API 33, Adreno 640, Vulkan.

The user must install only the dedicated diagnostic APK for this experiment. The test report must include:

- exact PR head SHA and CI run;
- diagnostic APK artifact ID and SHA-256;
- device model / Android version / GPU / backend actually reported;
- pass/fail for each test-matrix item;
- relevant diagnostic log excerpt;
- screenshots of both alternatives, where available.

A successful Android build or Naga validation alone is not device-runtime evidence.

## 8. Decision gate

Do not select a production strategy until both alternatives have:

- successful Bevy 0.15 pipeline creation;
- successful target-device Vulkan execution;
- correct six-face and greedy-repeat behavior;
- no observed atlas bleed or array-layer errors;
- comparable memory/upload/frame-time observations.

If one alternative fails, preserve the failure evidence and determine whether it is an implementation defect or a platform limitation before excluding it.

## 9. Explicit non-goals and safety boundaries

- No production renderer/material replacement.
- No changes to terrain mesh generation or greedy meshing.
- No edits to world simulation, player physics, touch controls, or camera behavior.
- No Minecraft/Mojang assets, APK reads, package discovery, or third-party proprietary resources.
- No changes to user data, Production resources, or original R2.
- No merge to `main` without a separate explicit user approval.
