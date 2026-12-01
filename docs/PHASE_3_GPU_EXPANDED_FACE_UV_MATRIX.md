# Phase 3C GPU Diagnostic — Expanded Face and UV Matrix

## Build scope

This revision expands the isolated diagnostic scene in PR #18. It remains a separate APK using package ID `com.ustzyix.rustcraft.gpu`.

The scene now renders paired Atlas and Texture Array fixtures for six cube orientations:
- local +Z
- local -Z
- local +X
- local -X
- local +Y
- local -Y

Each orientation has a deliberately varied UV offset before the fragment shader applies `fract(mesh.uv)`:
- `0.0`
- `-0.25`
- `-1.0`
- `0.999`
- `1.0`
- `2.25`

The Atlas fixtures alternate between two atlas rectangles with contrasting synthetic colors. The Texture Array fixtures alternate between two array layers with corresponding colors. This makes tile/layer selection easier to distinguish visually.

## What this revision is intended to test

1. Whether the two material paths continue rendering on the target Android GPU.
2. Whether each of the six cube orientations presents a visible diagnostic face.
3. Whether negative, near-boundary, exact-integer, and greater-than-one UV offsets behave consistently under the current `fract` wrapping rule.
4. Whether atlas tile selection and array-layer selection remain distinguishable.

## Known limits

- The UV offsets are applied to each cube's UV attribute as a diagnostic transform. This is not yet a proof that every individual face of the production greedy mesh has correct UV orientation.
- The scene is not a definitive atlas-bleed test. Dedicated high-contrast boundary strips and sampling directly across gutter edges are still required.
- No mip-chain or filtering stress matrix is implemented here.
- No GPU timing, memory bandwidth, upload latency, or frame-time comparison is measured.
- A visual result must be confirmed on the target device; CI compilation does not establish device correctness.

## Device evidence required

After CI passes and a new APK is installed, capture a screenshot and report whether all six orientation fixtures render for both columns. In particular, check for missing faces, unexpected colors, discontinuities, or visible sampling from the neighboring atlas tile.

Do not select a production strategy based on this diagnostic alone. No production renderer, greedy mesher, world, physics, controls, or original assets are modified by this diagnostic feature.
