# Phase 3C GPU Atlas Bleed Stress Test

## Purpose

This diagnostic adds high-contrast texel bands at the boundaries of two synthetic atlas tiles and corresponding texture-array layers. It is intended to make cross-tile color contamination visible on the target Android GPU.

## Fixture design

- Atlas: two 16x16 logical tiles with edge-extruded gutters in a 36x18 image.
- Tile 0 interior: red/yellow checkerboard; boundary texels and their gutters: magenta.
- Tile 1 interior: blue/cyan checkerboard; boundary texels and their gutters: lime.
- Texture Array: matching two 16x16 layers with the same interior and boundary color scheme.
- UV offsets: `0.001`, `0.999`, `-0.001`, `-0.999`, `1.0`, and `2.25`.
- Fragment mapping continues to use `fract(mesh.uv)` for both paths.

## Visual interpretation

Expected Atlas samples should remain within the selected tile's rectangle:
- Tile 0 may show its own magenta edge band, but must not show tile 1's blue/cyan or lime colors as contamination.
- Tile 1 may show its own lime edge band, but must not show tile 0's red/yellow or magenta colors as contamination.

Texture Array is the control path: each layer should show only its own interior and edge colors.

A clear unexpected mixture of the neighboring tile's colors near an edge is a failure requiring investigation of rectangle bounds, sampler filtering, gutter construction, and UV wrapping.

## Important limits

- This is a visual stress fixture, not a formal GPU readback/pixel-comparison test.
- It does not yet test mipmapped atlas levels or anisotropic filtering.
- CI can validate compilation and tests, but only the target-device screenshot can provide runtime visual evidence.
- Do not infer a production performance winner from this test.

## Device validation checklist

1. Install the newest GPU Diagnostic APK built from this branch.
2. Confirm both Atlas and Texture Array columns render.
3. Inspect the magenta and lime boundary bands.
4. Look for neighboring tile colors bleeding across the Atlas boundary.
5. Compare with the corresponding Texture Array layer.
6. Report whether the app remains responsive.

No production renderer, world, greedy mesher, gameplay, original assets, or main branch is changed by this diagnostic.

## Target-device screenshot observation

- Target device context: Xiaomi M2102J20SG, Android 13, Adreno 640.
- The user supplied a screenshot from the high-contrast stress APK.
- Both Atlas and Texture Array fixture columns render all six visible positions.
- Texture Array shows the magenta/lime edge bands clearly on the visible fixtures.
- The Atlas column shows the checker interiors and no obvious neighboring tile color contamination at the screenshot's displayed scale.
- The Atlas edge bands are not as clearly distinguishable in this screenshot as the Texture Array bands. Therefore this is not a conclusive pass of the Atlas boundary-sampling test.

### Assessment

Result: **inconclusive / no obvious cross-tile bleed observed at the captured scale**. The screenshot supports that both sampling paths render, but does not prove zero atlas bleed. A larger close-up boundary fixture or pixel-readback test is required to verify the Atlas edge bands and detect subtle contamination. No production strategy is selected.


## Updated target-device result — widened boundary-band build

- Build commit: `6996ccaeffedae183d303b4d906def4fdc9f465c`.
- CI Run: `46875161136` — successful Rust tests, Normal/Developer/GPU Diagnostic APK builds, APK verification, and artifact upload.
- Artifact: `15599869107`; SHA-256 `52211e3f029a25dba176f30bff791ddb52acb0fcaa9732df5acee4b5484690db`.
- The GPU Diagnostic APK contains the ARM64 native library and was installed on the target device.
- User screenshot shows both Atlas and Texture Array fixture columns and all six fixture positions.
- The widened three-texel Magenta/Lime synthetic edge bands are clearly visible.
- Checker interiors remain visually distinguishable; no obvious neighboring-tile color contamination is visible at the screenshot's displayed scale.
- User separately confirmed Android portrait/landscape orientation changes without freezing.
- Camera rotation/touch interaction is not applicable: this isolated diagnostic has a fixed camera and no touch-control systems.

### Updated assessment

The widened synthetic boundary-band visibility check passes on the target device. Obvious cross-tile contamination was not observed at the screenshot's displayed scale. This is not a pixel-level proof of zero bleed and does not measure performance.

### Production-parity limitation discovered during source review

The diagnostic's atlas is still a hard-coded synthetic 36x18 image with two tiles and one-pixel edge-extruded borders. Its atlas rectangles are manually specified. The production CPU atlas in `src/resource_atlas.rs` instead uses deterministic shelf packing, a 1024-pixel width, power-of-two used height, two-pixel edge-extruded gutters, and dynamically calculated tile regions.

Therefore this device result validates the isolated fragment-sampling concept, but it does not yet validate the actual production CPU atlas layout end to end.

### Next required gate

1. Feed actual `CpuTextureAtlas` output and its dynamic `AtlasRegion` coordinates into the GPU diagnostic material.
2. Compare the same source textures and UV cases against equivalent Texture Array layers.
3. Add minification/magnification and mip/filter tests where supported by the current Bevy 0.15 pipeline.
4. Measure GPU frame time and peak CPU/GPU texture memory independently on the target device.
5. Keep production renderer integration blocked until those results are reviewed.

No production renderer, world, greedy mesher, gameplay, original assets, or `main` branch is changed by this diagnostic.

## Production-parity fixture implementation — pending CI and device evidence

The diagnostic source has now been changed to remove the hard-coded 36x18 atlas and manual atlas rectangles.

- Two original 16x16 synthetic source textures are created once as `DecodedTexture` values.
- `CpuTextureAtlas::build` packs those exact source textures using the production shelf-packing implementation and its configured two-pixel extruded gutters.
- The Atlas GPU image is uploaded from the returned `CpuTextureAtlas.rgba8`, using the returned atlas width and height.
- Atlas material rectangles are derived from each actual `AtlasRegion`, with UV endpoints mapped to the first/last interior texel centers to match `CpuTextureAtlas::map_fragment_tile_uv`.
- Texture Array layers are built from the same original `DecodedTexture.rgba8` buffers in the same deterministic order.
- Both paths continue to use the same repeated mesh UV inputs and six orientation fixtures.

This closes the earlier layout mismatch at the source-code level. It does not yet prove runtime correctness: exact-head CI must compile the updated diagnostic, and the new APK must be installed and visually checked on the target device.

### New evidence boundary

- Production CPU atlas layout parity: implemented in source; CI pending.
- Shared source pixel parity between Atlas and Array: implemented in source; CI pending.
- Android GPU sampling parity: pending new device screenshot.
- Filtering/mipmap stress: not implemented yet.
- GPU frame-time and memory comparison: not measured.
- Production renderer decision: still blocked.
