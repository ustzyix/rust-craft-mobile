# Rust Craft Mobile — Target Architecture

Last updated: 2026-12-02 (PR #11 merged; Phase 3 resource pipeline design started)  
Repository: `ustzyix/rust-craft-mobile`

## 1. Product direction

Build an original Android voxel sandbox using Rust and Bevy. The game engine, world simulation, rendering, player controls, and mod runtime are developed as this project's own implementation. Android integration may discover and read eligible resources from a separately installed game package when the user has the right to use those resources. The original game APK must remain untouched.

The project must remain useful without Minecraft installed: original fallback/procedural assets and a clearly identified default resource set are required.

This is an architecture target, not a statement that every subsystem already exists. Implementation status is tracked in [ALIGNMENT_AUDIT.md](ALIGNMENT_AUDIT.md) and [ROADMAP.md](ROADMAP.md).

## 2. Architectural layers

```text
Android App Shell
  ├── Package / Storage Integration
  │     ├── installed-package discovery
  │     ├── base + split APK metadata
  │     └── bounded, read-only resource access
  │
  ├── Resource Pipeline
  │     ├── resource-pack discovery and validation
  │     ├── JSON metadata parsing
  │     ├── image decoding
  │     └── runtime Texture Atlas + fallback assets
  │
  ├── Game Runtime (Rust + Bevy)
  │     ├── authoritative World / Chunk / Block data
  │     ├── terrain generation and persistence
  │     ├── collision and player simulation
  │     ├── mining / placing and game rules
  │     └── client renderer / camera / touch UI
  │
  ├── Mod Runtime
  │     ├── pack manifest and schema validation
  │     ├── data-driven JSON definitions
  │     └── capability-limited script interpreter
  │
  └── Networking Boundary
        ├── local in-process server for single-player
        ├── LAN server/client transport
        └── later online server/client transport
```

## 3. Game engine — Rust + Bevy

### Server-authoritative simulation

The server side owns world state and game rules: chunks, block state, terrain generation, collision, player movement state, mining/placing validation, and future persistence. The client owns presentation: Bevy render entities/assets, camera, audio, touch controls, and UI.

Single-player should run the server in-process. The boundary must be expressed through messages/commands or a stable simulation API so LAN/online clients can be added without duplicating or rewriting game rules. This is a logical authority boundary today, not a claim that a separate process or network server exists.

### Voxel world

- Chunk dimensions currently established as 16×16×16.
- Stable block identifiers and integer world/chunk/local coordinate conversion.
- Deterministic terrain generation.
- CPU-side visible-face culling and greedy meshing.
- Bevy mesh conversion with positions, normals, UVs, and indices.
- Future work: chunk streaming, edit-driven mesh invalidation, asynchronous generation, persistence, and profiling on target Android hardware.

Avoid one Bevy entity per block. Mesh and render at chunk/material granularity.

### Player simulation and controls

PR #11 currently implements a visible Player body, safe-spawn validation, KinematicBody gravity/collision simulation, keyboard debug movement, and a client-side third-person camera follow in an open Draft PR. Its exact-head CI has passed, but the feature is not merged and physical-device validation is pending. The virtual joystick, touch camera look, jump UI, and mining/placing controls are not implemented.

The latest Draft head moves local keyboard collection into ClientPlugin and passes normalized, frame-scoped intent through a local `PlayerInput` resource consumed by ServerPlugin. Server simulation mutates PlayerBody state only; ClientPlugin synchronizes the visual Transform and follows it with the camera. This is a useful in-process single-player boundary, not a network protocol: a later multiplayer client must replace the local resource bridge with validated server commands. Exact-head CI Run `46695725771` passed 35/35 tests and both APK builds. Physical-device validation remains pending.

## 4. Android integration and resource access

### Package discovery

The intended Minecraft package identifier is `com.mojang.minecraftpe`. The Android layer should use PackageManager to determine whether it is installed and inspect package metadata such as `sourceDir` and `splitSourceDirs` where the platform grants access.

This is a research item, not an established capability. Before implementation, test on the project's Android 13 target device:
- package visibility declarations and whether PackageManager can resolve the package;
- availability and readability of base/split APK paths from this app's UID;
- asset-pack/dynamic-feature delivery behavior;
- Android scoped-storage and file-descriptor restrictions;
- behavior when the game is absent, updated, partially installed, or its resource layout changes.

Do not assume that discovering a package grants permission to read every file inside it. Do not bypass Android access controls, signature checks, package protections, or user consent.

### Read-only resource pipeline

- Treat installed game package files as immutable input; never patch, re-sign, replace, or modify the original APK.
- Do not copy proprietary game assets into this repository, CI artifacts, or distributed APKs.
- Prefer bounded streaming or read-only file-descriptor access. Avoid extracting whole archives or loading unbounded content into RAM.
- Validate archive entry paths, sizes, compression ratios, image dimensions, JSON depth/size, and duplicate names before parsing.
- Keep source provenance and user-selected resource-pack priority visible.
- Use original/procedural fallback textures if no eligible external resource is available.

### Resource parsing and Texture Atlas

Candidate Bedrock resource metadata includes files such as `blocks.json` and `terrain_texture.json`; exact schemas and version compatibility must be researched against the installed resource format and tested fixtures. They are not guaranteed stable APIs.

Pipeline stages:
1. discover an eligible pack/source;
2. validate manifest/version and allowed file types;
3. parse metadata into typed internal definitions;
4. resolve texture identifiers to archive entries;
5. decode images under explicit memory/dimension limits;
6. pack atlas pages and generate UV regions;
7. expose immutable material/texture handles to the renderer;
8. fall back cleanly when an entry is missing or unsupported.

Do not hard-code assumptions about a single game version into the engine core.

## 5. Mod system

The target format includes `.mcpack` (and optionally ZIP containers where appropriate). A mod manager should provide import, listing, enable/disable, dependency/version checks, validation results, and clear failure diagnostics.

Use data-driven JSON definitions for blocks/items/entities/recipes or other supported content. Define a versioned schema, migration policy, limits, and deterministic load order before exposing content to gameplay.

A script interpreter such as Rhai may be evaluated for controlled extension points. Scripts must run with an explicit capability allowlist and resource budgets. By default, scripts must not receive arbitrary filesystem, network, process, JNI, reflection, or unrestricted engine access. No native JIT or arbitrary native code loading is assumed on Android. Script APIs must be versioned and tested for deterministic behavior.

## 6. Multiplayer boundary

- The server is authoritative for world changes, collision-relevant state, and gameplay rules.
- The client sends input/intent and renders confirmed or predicted state.
- Single-player uses the same server simulation API locally.
- LAN multiplayer is the first network milestone; online hosting/authentication/security is later.
- Evaluate Bevy-compatible transport libraries only after the message protocol, tick model, ownership, persistence, and disconnect/reconnect semantics are specified.
- Never trust client-submitted block edits or movement as authoritative.

## 7. Reference-project research and legal boundaries

### Starling / Horizon

Starling is a project-specific Android port of Horizon, described as a Rust rewrite of Minecraft Java Edition 26.3; it is not simply a generic clean-room voxel-engine sample. Its architecture and rendering ideas may inform research, but this project must not copy its code or assume its assets/content are available for reuse.

The reviewed Starling licensing includes PolyForm Shield 1.0.0 and Starling Additional Terms 1.0. The additional terms contain conditions and restrictions that require a project-specific compatibility review, including restrictions around competing products and conditions associated with permitted forks. Therefore:
- use it as a conceptual/research reference only unless legal review explicitly approves a particular reuse;
- do not copy source files, algorithms expressed as code, branding, assets, or content into this repository;
- record the exact upstream license revision and obtain a compatibility review before any proposed code reuse.

### SMAPI-Android-Launcher

This project is a Stardew Valley + SMAPI Android launcher, not a Minecraft Bedrock loader. Its transferable research topics are Android launcher lifecycle, installed-game detection, file/runtime management, mod management, and diagnostics. Its implementation is .NET 9 / GPL-3.0 and its game-specific assembly extraction, Harmony patching, and Mono runtime approach are not a design mandate for this Rust/Bevy application.

Do not copy code from it without a separate GPL compatibility and architectural review. Do not treat its game-specific integration as evidence that Minecraft Bedrock APK assets are readable by this app.

### LeviLauncher-Android

LeviLauncher is a Bedrock launcher/integration reference. The reviewed code demonstrates base/split APK inventory, AssetManager path setup, version-specific runtime preparation, resource-pack lifecycle, and JNI-backed NBT/LevelDB world tools. The reviewed repository does not provide evidence of Mojang Bedrock Engine source being included. Its native game-library preparation and `.so` mod loading are game-runtime-specific and are not part of our independent Rust/Bevy design.

Use architectural patterns only until file-level license/provenance review is complete. GitHub reports Apache-2.0 at the repository root, while bundled components have separate notices (including MPL-2.0 and BSD-3-Clause). See [LEVI_LAUNCHER_RESEARCH.md](LEVI_LAUNCHER_RESEARCH.md) for exact reviewed paths, findings, and the Android 13 proof plan. Package visibility and actual APK resource readability remain unverified on our device.

### General IP rules

- No Minecraft/Mojang source code, proprietary assets, sounds, models, textures, or other copyrighted content may be committed to Git or bundled in distributed builds without explicit rights.
- User-installed game content remains on the user's device and is accessed only through platform-permitted, user-authorized read-only paths.
- The project identity, app icon, name, UI, and original fallback assets must be distinct and independently created.
- Re-check upstream licenses and platform policies before implementation; this document is engineering guidance, not legal advice.

## 8. Quality gates

Every subsystem must have:
- host unit tests for pure parsing/simulation logic;
- malformed-input, boundary, and resource-exhaustion tests where applicable;
- Android ARM64 build and package/signature verification;
- device validation on the target Android 13 / Adreno 640 / Vulkan device for platform/render/input behavior;
- diagnostics that distinguish unsupported features from fatal errors;
- evidence tied to the exact tested commit and retained in the PR/Roadmap.

Application code stays on isolated feature branches and Draft PRs. Direct `main` updates are limited to project documentation/status where allowed. No PR is merged without the existing [MERGE_POLICY.md](MERGE_POLICY.md) gate and explicit approval for that PR.


## 9. Reference-project research update — 2026-12-02

The detailed research records are:
- [SMAPI Android Launcher](SMAPI_ANDROID_LAUNCHER_RESEARCH.md)
- [Starling / Horizon](STARLING_RESEARCH.md)
- [LeviLauncher Android](LEVI_LAUNCHER_RESEARCH.md)

The references are complementary, not interchangeable:

| Reference | Useful concepts | Not our target |
|---|---|---|
| SMAPI-Android-Launcher | Android package/split discovery, staged preparation, launcher status, mod-manager UX, progress and logs | Stardew/.NET/Mono/Harmony runtime and GPL source |
| Starling / Horizon | Published design for multi-touch controls, resource-pack layering, atomic reload, diagnostics, performance and parity tests | Java Edition 26.3 game logic, Java resource formats, Starling/Horizon source |
| LeviLauncher | Bedrock package inventory, resource-pack lifecycle, NBT/LevelDB tooling | Game runtime injection, native game hooks, unresolved Mojang-namespaced source provenance |

Starling's license changed at commit 65af189eb16a2de92fb3e416c3fd3a0adf6b2fa7: content before the documented MIT baseline 97dd36553a67cbd7af3038603464f7725b9efaa0 retains its prior license, while later changes use PolyForm Shield 1.0.0 plus Starling Additional Terms 1.0. The current contribution rules also restrict reading source from PolyForm and other listed licenses. Our review therefore used documentation and repository/license metadata only and did not inspect Starling implementation source. No code reuse is approved.

SMAPI-Android-Launcher is GPL-3.0. Its source was inspected for architecture, but no code is copied or approved. Any future source reuse would require a separate GPL compatibility and distribution review.

**Adoption rule:** adopt independently designed engineering principles, not code, branding, proprietary assets, Java Edition compatibility behavior, or game-specific runtime hooks. Our target remains an original Rust + Bevy engine with read-only, permission-checked Android integration and our own versioned content formats.
