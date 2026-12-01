# Starling / Horizon Research

Last reviewed: 2026-12-02 (UTC)  
Repository: https://github.com/starling-client/starling  
Reviewed ref: starling  
Reviewed commit: 65af189eb16a2de92fb3e416c3fd3a0adf6b2fa7  
License transition commit: 65af189eb16a2de92fb3e416c3fd3a0adf6b2fa7  
Last MIT baseline: 97dd36553a67cbd7af3038603464f7725b9efaa0

## 1. Executive conclusion

Starling is an Android port of Horizon, a Rust rewrite of Minecraft: Java Edition 26.3. It is a substantial Rust game/client project with extensive documentation for world generation, rendering, resource packs, touch controls, diagnostics, mod APIs, and parity testing.

It is not a Bedrock Edition engine or a general-purpose clean-room voxel sample. Its data formats, gameplay behavior, and compatibility target are Java Edition 26.3. Rust Craft Mobile targets an original voxel sandbox with a Bedrock-inspired resource-pack integration path, so Starling is useful for architectural research and test methodology, not as a direct engine or resource-format dependency.

## 2. Audit scope and licensing boundary

The repository tree contains approximately 12,919 entries and repository metadata reports a very large source tree. This review examined the README, CONTRIBUTING guide, LICENSE and license history, architecture and subsystem documentation, Android controls/diagnostics documentation, build and benchmark documentation, world/resource/mod documentation, and repository structure.

**This was a documentation and repository-structure audit, not a source-code audit.** The current CONTRIBUTING guide explicitly sets restrictive rules about reading source from projects under PolyForm and other listed licenses. To respect that boundary, no Starling/Horizon implementation source files were opened or copied. The file/path references below are those explicitly named in the project's own documentation.

### License history

- Commit 97dd36553a67cbd7af3038603464f7725b9efaa0 (2026-11-28) is identified by the current LICENSE as the last commit under the prior MIT license.
- Commit 65af189eb16a2de92fb3e416c3fd3a0adf6b2fa7 (2026-11-29) changes the license for later contributions to PolyForm Shield 1.0.0 plus Starling Additional Terms 1.0.
- The current LICENSE says pre-baseline content remains under its prior license; later changes are covered by the new terms, subject to the import list and third-party notices.
- The Additional Terms define conditions for permitted forks, including source availability, free distribution, no ads/paid features/data trading, product-wide conditions, and distinct branding/identity. Whether a particular product or use is permitted is a legal question; this research does not provide legal clearance.
- CONTRIBUTING further says not to read, copy, translate, or paraphrase source from projects under its listed restricted licenses, including PolyForm. This is why this review intentionally stays at the documentation level.

**Decision:** no Starling/Horizon source code, assets, branding, or implementation fragments are approved for Rust Craft reuse. Use independently designed concepts only. Re-check the exact license at the commit before any future proposal involving code.

## 3. Project architecture from the published documentation

### 3.1 Engine and Android platform split

The documentation describes the playable game in the Horizon Rust workspace, with the Android-specific app layer in the Starling repository. The architecture guide identifies distinct crates for client/gameplay, world data, rendering, input, server, launcher, platform integration, and mod subsystems.

The contribution guide distinguishes:
- shared game behavior, world generation, rendering, menus and gameplay, which belong upstream in Horizon and are checked against vanilla;
- Android packaging, Android entry point, touch controls, imports and phone-specific behavior, which belong in Starling;
- mod API and mod-related development, which is directed to a separate Horizon fork/repository.

Transferable principle: keep platform packaging and device-specific input separate from core world/game rules. Rust Craft's Bevy ClientPlugin / ServerPlugin split is directionally compatible, but our own boundaries should remain smaller until their responsibilities are proven.

### 3.2 Voxel world, chunk generation and parity

The world-generation documentation describes a staged generator: structures, biome/climate selection, noise/density, surface rules, carvers, decoration/features and structure pieces. The project documents differential harnesses that compare generated chunks against the pinned Java Edition implementation, including block states, biomes, block entities and scheduled ticks.

The architecture documentation also identifies chunk meshing, world streaming, save/load, multiplayer and renderer work as separately testable areas.

Transferable principles:
- define subsystem boundaries and deterministic inputs (seed, version, pack set);
- test chunk generation at stage level and whole-chunk level;
- compare outputs against a known specification/reference when compatibility is a requirement;
- keep CPU world data and renderer upload as separate stages;
- measure cold load, chunk readiness, frame-time percentiles and memory rather than relying on a single FPS number.

This is a testing-method reference only. Java Edition parity does not establish Bedrock parity, and Rust Craft should not import Starling's Java-specific behavior or data assumptions.

### 3.3 Rendering and performance

The published graphics documentation describes graphics settings, quality presets, render/simulation distance, resolution scaling, culling and shader options. The performance report records CPU/GPU frame times and rendering counters on a POCO F6 Pro with Adreno 740 and Android 16.

Those measurements are device- and build-specific. They cannot predict performance on Rust Craft's target device (Adreno 640, Android 13). The useful lesson is the measurement discipline: test the release optimization profile, isolate scenes, record CPU and GPU separately, include frame-time percentiles and worst frames, and document the device/driver/settings.

The Android architecture documentation also describes GPU/backend capability differences and compatibility fallbacks. Rust Craft should keep renderer capability checks explicit and verify Vulkan behavior on the actual device before considering another backend.

### 3.4 Touch controls and input ownership

The Android controls documentation describes a configurable control hub with MCPE/GoyControl layouts, a visual editor, independent sizing/properties, presets, undo/redo, joystick and aiming settings, sensitivity, gyroscope, virtual pointer, button behavior, and multiple simultaneous events. It also documents explicit input-device selection, focus/IME handling and releasing touch ownership when focus changes.

Transferable principles:
- separate movement joystick ownership from camera-look ownership;
- track active pointer/finger identity and release it on cancel, focus loss and lifecycle transitions;
- make sensitivity, layout and button behavior configurable;
- persist layouts separately from the engine's simulation state;
- test multitouch, text entry, pause/resume and Android Back behavior on-device.

Rust Craft should first implement a small stable default layout (movement, look, jump, interact) and only later add a visual editor.

### 3.5 Resource packs and content loading

The resource-pack documentation describes folder/ZIP discovery, pack metadata and compatibility ranges, ordered pack precedence, overlays/filters, a shared resource view, and layered merging for stack-like resources. Reloading prepares a new generation on a worker and publishes it only after loading succeeds; readers holding the previous generation can finish safely.

Transferable principles:
- version and validate pack manifests;
- define deterministic pack priority and conflict rules;
- avoid eagerly unpacking every archive entry;
- parse and decode off the render thread;
- build a complete candidate resource generation, then atomically activate it;
- retain the previous working resource set if reload fails.

The formats are Java Edition formats and are not compatible with Bedrock mcpack by default. Rust Craft must define its own supported Bedrock-inspired schema and fixtures.

### 3.6 Diagnostics and profiling

The Android diagnostics documentation describes bounded log/crash inputs, startup/session checkpoints, Android exit history, optional CPU/GPU performance recording, GPU pass timings, symbol artifacts, diagnostic ZIP limits, and explicit user-driven sharing. It notes that missing clean-exit markers do not by themselves prove a crash, and that GPU timing may be unavailable rather than zero.

Transferable principles: structured session phases, bounded logs, build IDs, crash/exit classification, performance reports with percentiles, optional profiling overhead, privacy-aware export, and matching symbols to the exact binary.

This is a high-value design reference for improving Rust Craft's existing Developer Diagnostics APK.

### 3.7 Mod and extension architecture

The documentation distinguishes data-only content packages (.hmod) from code-bearing native/WASM mod paths and describes manifests, pinned SDKs, validation, registries, capabilities, host interfaces, transactions and testing fakes. It also states that mod development is maintained in a separate repository.

Rust Craft's approved direction is intentionally narrower: .mcpack/ZIP import, versioned JSON definitions and a capability-limited Rhai interpreter. Do not adopt Starling's native mod compilation or its Java-specific mod API. The useful design ideas are strict manifests, schema validation, load phases, explicit capabilities, transactions, deterministic admission and test doubles.

### 3.8 Build, CI and reproducibility

The published build instructions describe Rust + Android NDK/cargo-ndk, JDK and Python tooling, per-ABI APKs, pinned preparation inputs, and CI artifacts. The docs also describe preflight checks and subsystem-specific test selection.

Transferable principles: pin toolchains, keep preparation inputs checksum-verified, separate host tests from Android packaging, build the exact tested commit, retain symbols/artifacts, and run focused checks based on changed subsystem boundaries. Do not copy build scripts or toolchain versions without checking compatibility with Bevy 0.15 and our current CI.

## 4. Adoption map for Rust Craft Mobile

| Priority | Concept | Our destination | Decision |
|---|---|---|---|
| P0 | Independent client/platform vs world simulation boundary | ClientPlugin / ServerPlugin | Continue our existing design; do not import code |
| P1 | Multi-touch pointer ownership and editable control concepts | Android touch controls | Implement pointer-safe joystick/look first; editor is later |
| P1 | Bounded diagnostics, session checkpoints, performance summaries | Developer Diagnostics | Adopt design principles and limits suited to our app |
| P1 | Layered resource view and atomic reload | Resource Loader | Adapt to our own schema and archive constraints |
| P1 | Deterministic generation and differential test methodology | Terrain/chunk tests | Use only where a formal reference/specification exists |
| P2 | Mod manifest, capability model, validation and test fakes | JSON/Rhai Mod Runtime | Design independently; no native code mods |
| P2 | Frame-time and memory benchmark discipline | Performance phase | Measure on Adreno 640 / Android 13; Starling numbers are not transferable |
| Excluded | Java Edition runtime/data/compatibility implementation | None | Different target game and format |
| Excluded by default | Starling/Horizon source, branding, assets, mod runtime code | None | License/source-reading restrictions; no reuse approval |

## 5. What this changes in our plan

1. Finish the current Player milestone and its physical-device acceptance before expanding input features.
2. Implement a pointer-ID-aware virtual joystick and independent camera-look region, with focus/cancel cleanup.
3. Improve Developer Diagnostics before large resource-loading work: session phases, bounded export, build/commit identity, and opt-in performance capture.
4. Design the resource pipeline around a versioned manifest, pack priority, bounded archive reads, worker-side preparation and atomic activation.
5. Define JSON schemas and capability boundaries before .mcpack support or Rhai execution.
6. Add deterministic tests and performance baselines on the actual Adreno 640 / Android 13 target.
7. Keep Bedrock compatibility claims separate from Java Edition parity examples.

## 6. Source links

- [Repository](https://github.com/starling-client/starling)
- [Reviewed branch commit](https://github.com/starling-client/starling/commit/65af189eb16a2de92fb3e416c3fd3a0adf6b2fa7)
- [License transition commit](https://github.com/starling-client/starling/commit/65af189eb16a2de92fb3e416c3fd3a0adf6b2fa7)
- [Last MIT baseline](https://github.com/starling-client/starling/commit/97dd36553a67cbd7af3038603464f7725b9efaa0)
- [README](https://github.com/starling-client/starling/blob/starling/README.md)
- [Architecture guide](https://github.com/starling-client/starling/blob/starling/docs/architecture.md)
- [Android controls](https://github.com/starling-client/starling/blob/starling/docs/android-controls.md)
- [Android diagnostics](https://github.com/starling-client/starling/blob/starling/docs/android-diagnostics.md)
- [Resource packs](https://github.com/starling-client/starling/blob/starling/docs/resource-packs.md)
- [World generation](https://github.com/starling-client/starling/blob/starling/docs/world-generation.md)
- [Contribution/license rules](https://github.com/starling-client/starling/blob/starling/CONTRIBUTING.md)
- [License](https://github.com/starling-client/starling/blob/starling/LICENSE)
