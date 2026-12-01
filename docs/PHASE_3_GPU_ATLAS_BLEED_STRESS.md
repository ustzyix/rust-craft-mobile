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
