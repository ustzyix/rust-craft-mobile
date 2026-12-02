# Phase 3C GPU Strategy Spike

**Status: isolated shader-language prototype; no production strategy selected.**

## Scope and invariants

This spike compares two shader sampling approaches for the existing greedy-mesh UV contract. It follows the CPU atlas prototype in PR #14 but is independently based on `main` so its CI can run without depending on an unmerged PR.

- Preserve greedy meshing and tile-space UVs (0..quad width/height).
- Apply repeat wrapping in the fragment stage; never collapse UVs at mesh vertices.
- Keep server/world simulation independent of GPU resources.
- Do not change the live Bevy renderer, materials, world, assets, or gameplay.
- Use only original synthetic/test data. No Minecraft or third-party proprietary assets.
- A passing WGSL parser/validator test is not evidence of Bevy pipeline compatibility or Adreno/Vulkan runtime success.

## Prototypes

### A. Custom atlas shader

Source: `shaders/atlas_sampling.wgsl`

- One 2D texture plus sampler.
- Per-face normalized rectangle identifies the first and last interior texel centers.
- Fragment shader applies `fract(tile_uv)`, then maps into that rectangle.
- Atlas packing can support differently sized source textures, subject to atlas limits.
- Atlas needs per-face rectangle data and carefully generated gutters/center-safe bounds.
- Main risk: per-face metadata transport and Bevy material/pipeline integration.

### B. Texture-array shader

Source: `shaders/texture_array_sampling.wgsl`

- One 2D array texture plus sampler.
- Per-face integer layer selects a texture.
- Fragment shader applies `fract(tile_uv)` and samples the selected layer.
- No atlas rectangle or inter-entry atlas bleed.
- All layers must share dimensions, format, and mip structure; variable source sizes require normalization/padding/resampling.
- Main risk: array texture binding and material/pipeline support on the target renderer/GPU.

## Automated checks

Rust unit tests parse and validate both WGSL modules with Naga. This catches shader-language and type/validation errors only. It does not compile a complete Bevy render pipeline, create GPU resources, or execute the shaders.

## Evidence matrix

| Gate | Atlas shader | Texture array |
|---|---|---|
| WGSL parse + validation | Required | Required |
| Repeat for negative and multi-tile UVs | CPU reference + device test | CPU reference + device test |
| Six face orientations | Requires face-rect mapping | Requires layer mapping |
| Adjacent-entry bleed | Must prove with gutters/center bounds | Not applicable between layers |
| Variable texture dimensions | Naturally supported by rectangles | Requires common layer dimensions |
| Bevy 0.15 pipeline integration | Not tested | Not tested |
| Android Vulkan / Adreno target | Not tested | Not tested |
| Memory/upload/frame-time comparison | Not measured | Not measured |

## Decision

**No winner is selected.** The current evidence is insufficient to select either option. The next implementation gate must integrate both alternatives behind an isolated diagnostic scene or equivalent render test, use generated original textures with high-contrast borders, and verify:

1. Greedy quads wider and taller than one tile repeat correctly.
2. Negative and boundary UVs wrap consistently.
3. All six face orientations select the intended texture.
4. Atlas samples never bleed into adjacent entries.
5. Both shader paths compile through the actual Bevy 0.15 pipeline.
6. The target Android Adreno/Vulkan device shows no pipeline errors and acceptable memory/frame-time behavior.

Only after these gates should the architecture plan record a production choice. If either path cannot be supported safely, retain the CPU prototype and defer renderer integration rather than weakening greedy meshing or shipping an unverified shader.
