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

## Target-device visual result — user screenshot

- Diagnostic APK: expanded face/UV matrix build from PR #18, CI Run `46734056154`, commit `08e2bc400a3aa7cd8286268f98df20f6f6db5233`.
- Device: Xiaomi M2102J20SG, Android 13, Adreno 640.
- User supplied a screenshot showing the six fixture positions in both Atlas and Texture Array columns.
- All six fixture positions are visibly rendered in both columns.
- Contrasting red/yellow and blue/cyan synthetic patterns are visible, allowing the two texture selections/layers to be distinguished.
- No obvious black or missing-texture region is visible in the supplied screenshot.

### Evidence boundary

This is a visual pass for the six displayed diagnostic fixture positions and both material paths on the target device. It does not independently prove every face of a production greedy mesh has correct UV orientation, nor does it prove zero atlas bleed under adversarial boundary sampling, filtering, or mipmap conditions. The screenshot alone also does not provide performance measurements.

### Remaining work

- Add dedicated high-contrast atlas gutter/boundary stress fixtures.
- Add minification/magnification and mip/filter stress where supported by the current diagnostic pipeline.
- Capture device evidence for those cases.
- Measure frame time and memory/upload behavior separately before choosing a production strategy.
