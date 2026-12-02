# Phase 3C GPU Runtime Diagnostic — Device Smoke-Test Record

## Build under test

- Pull request: #18
- Branch: `feat/phase-3c-gpu-runtime-diagnostic`
- Commit tested: `daed092e8f75f1518d54251cfc0a38366fe7cf0c`
- Workflow run: `46731456539` (success)
- Artifact: `15533985802`
- Artifact SHA-256: `a7e1fe5fb19102d9bc4bdf3f37700f7c082f5704f5f7fd08387c0d858201c5b6`
- Diagnostic package: `com.ustzyix.rustcraft.gpu`
- Device context: Xiaomi M2102J20SG, Android 13, Adreno 640

## User-reported device result

The user installed and opened the GPU Diagnostic APK and supplied a screenshot showing both test cubes.

| Check | Result | Evidence boundary |
|---|---|---|
| Atlas material visible | PASS | Checker pattern rendered on visible cube faces |
| Texture-array material visible | PASS | Checker pattern rendered on visible cube faces |
| Both materials in one scene | PASS | Both cubes visible in the same frame |
| App remains responsive | PASS | User explicitly reported normal operation |
| Obvious black/missing material | NOT OBSERVED | Screenshot only |
| All six face orientations | NOT YET VERIFIED | Current camera view exposes only a subset of faces per cube |
| Atlas edge bleed at adversarial boundaries | NOT YET VERIFIED | Current pattern is not a dedicated boundary stress fixture |
| Negative and integer-boundary UV behavior | NOT YET VERIFIED | Not isolated in the current scene |
| Filtering/mipmap stress | NOT YET VERIFIED | Not isolated in the current scene |
| Performance comparison | NOT MEASURED | No frame-time or GPU timing instrumentation |

## Assessment

The first on-device Bevy 0.15 material/runtime smoke test passed for both atlas and 2D-array sampling paths on the target device. This is evidence that both material paths can render the synthetic test texture on the device.

It is not evidence that either strategy is production-ready, that all face orientations are correct, or that atlas bleeding is eliminated under boundary/filtering stress. No production strategy is selected by this result.

## Next validation work

1. Add asymmetric diagnostic texels/patterns so orientation and layer selection are distinguishable.
2. Add explicit fixtures for all six cube face orientations.
3. Add atlas samples close to both sides of tile boundaries, including gutter edges.
4. Exercise repeated UVs, negative UVs, and exact integer boundaries with an explicitly defined wrapping rule.
5. Add minification/magnification and camera-distance stress cases.
6. Keep the atlas and array fixtures visually comparable and capture device evidence.
7. Record performance separately; do not infer a performance winner from visual correctness.

No production renderer, greedy mesher, world, physics, controls, original assets, or main-branch code was changed by this device test.
