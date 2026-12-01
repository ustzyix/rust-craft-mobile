# SMAPI-Android-Launcher Research

Last reviewed: 2026-12-02 (UTC)  
Repository: https://github.com/NRTnarathip/SMAPI-Android-Launcher  
Reviewed ref: master  
Reviewed commit: 85613ac84222ca57dcb6283cc7ebe88bc53ebe7a  
Latest release checked: 2.2.0 (2026-11-30)  
Repository license: GPL-3.0

## 1. Executive conclusion

SMAPI-Android-Launcher is an Android launcher/integration project for Stardew Valley + SMAPI. It is useful as a reference for Android package discovery, base/split APK handling, file preparation, status presentation, mod management, progress UI, and diagnostic-log workflows.

It is not a Minecraft Bedrock launcher, a generic Android game runtime, or a voxel engine. Its implementation is tightly coupled to Stardew Valley, .NET/Mono, MonoGame, SMAPI, Harmony, and Stardew game assemblies. Rust Craft Mobile should adopt only independently implemented architectural ideas that fit Rust + Bevy.

No code from this GPL-3.0 repository is copied or approved for reuse. Any future source reuse requires a separate license and distribution review.

## 2. Repository snapshot and reviewed areas

The repository tree contained 216 entries at the reviewed ref. The project is primarily C# and targets Android.

| Area | Reviewed paths | Finding |
|---|---|---|
| Android build and manifest | Launcher/Launcher.csproj, Launcher/AndroidManifest.xml, global.json, Launcher/docs/building.md | .NET 9 Android app, arm64-only runtime identifier, Android API 28 minimum, JDK 17 for Android build tooling |
| Installed game discovery | Launcher/Tool/ApkTool.cs, Launcher/Tool/GameApkTool.cs | PackageManager lookup for Play Store and Galaxy Store package IDs; inspects base APK and split APK paths |
| Assembly extraction | Launcher/Game/GameAssemblyManager.cs, AssemblyStore/* | Reads Android .NET AssemblyStore formats and extracts managed assemblies from APKs |
| Game asset preparation | Launcher/Game/GameAssetManager.cs, Launcher/UI/GameCloner.cs | Copies Stardew assets/Content entries from the content APK into app-specific storage and caches preparation state |
| Runtime integration | Launcher/Game/SMAPIActivity.cs, Launcher/Game/MainActivityPatcher.cs, Launcher/Game/NativeLibManager.cs | Uses Harmony patches, custom Mono runtime and Stardew/MonoGame Activity integration |
| Mod lifecycle | Launcher/UI/ModInstaller.cs, Launcher/UI/ModTool.cs, Launcher/UI/JsonTreeEditor.cs | Imports ZIP mods, reads manifest.json, presents installed mods and edits JSON configuration |
| Diagnostics and task UX | Launcher/Tool/TaskTool.cs, Launcher/Tool/SmapiLogTool.cs, log UI | Progress dialog, log reading/filtering, explicit log upload/share and duplicate-upload avoidance |
| Save management | Launcher/UI/SaveManagerTool.cs | ZIP-based save import workflow |

## 3. Technical findings

### 3.1 Android package and split APK discovery

The launcher checks two package identifiers: com.chucklefish.stardewvalley (Play Store) and com.chucklefish.stardewvalleysamsung (Galaxy Store). It uses PackageManager to obtain package metadata, then uses PublicSourceDir and SplitSourceDirs to locate base, ARM64 and content APKs. The manifest declares package visibility queries for those game packages.

Transferable principle: model an installed application as a package record with a base APK and zero or more split APKs. Keep package lookup, version detection, split classification, and archive access separate. Report each capability independently.

Not proven for Rust Craft: this does not establish that Android 13 allows Rust Craft to resolve or read Minecraft Bedrock package files. Package names, split layout, access permissions, and delivery model differ. Our own target-device proof remains mandatory.

### 3.2 Asset and assembly preparation

The launcher extracts managed assemblies from Android's .NET AssemblyStore. It checks the base APK first and falls back to an ARM64 split when the base contains no assemblies. Separately, it opens the game's content APK as a ZIP archive and copies entries under assets/Content into app-specific external files storage.

Its clone-state JSON invalidates the copy when either launcher build code or game version changes. It then rewrites the copied Stardew assembly with Mono.Cecil and prepares the game runtime.

Transferable principles:
- separate discovery from extraction and runtime activation;
- keep extracted data in app-owned storage, not in the source APK;
- cache by source version and tool version;
- expose preparation progress and actionable failures;
- keep original package files untouched.

Limitations to avoid repeating: the inspected cache state is based on launcher build code and game version, rather than a per-file content manifest. For our resource pipeline, prefer source identity + schema version + file size/hash, bounded streaming, staged writes, and atomic publication. Avoid copying the entire source archive when only a small set of resources is needed.

### 3.3 Runtime launch and lifecycle

The game is launched through a dedicated Android game Activity. The integration applies Harmony patches, loads Stardew assemblies, connects the game's expected Activity instance, loads native dependencies, and forwards pause/resume behavior. It also triggers an emergency-save path during pause.

This is game-specific runtime integration. It is not needed for an independently implemented Rust/Bevy game. Rust Craft should use its own Android lifecycle and Bevy app state, not patch another game's Activity or runtime.

### 3.4 Mod management and configuration

The launcher supports ZIP-based mod installation, multiple mods in a pack, manifest-based name/version display, and minimum game/API version checks. Its UI supports browsing and managing mods, filtering/searching, and a tree-style JSON editor for configuration files.

Transferable principles:
- treat a pack as an installable unit with a manifest;
- show the result per source archive, including partial failures;
- separate import, validation, activation, and removal;
- provide structured JSON editing instead of forcing users to edit raw JSON;
- surface dependency/version incompatibility before activation.

SMAPI's manifest.json and mod API are Stardew-specific. They are not Bedrock mcpack schemas. Rust Craft must define and version its own manifest/schema, validate paths and resource budgets, and retain the approved JSON + capability-limited Rhai direction. Do not adopt arbitrary native library loading.

### 3.5 Diagnostics and progress UX

The project includes a status panel for launcher/game/SMAPI versions, a log viewer with severity filtering and paging, and an explicit log-sharing workflow. Before uploading, it computes SHA-256 and reuses the prior link if the log content is unchanged.

Transferable principles: local-first logs, explicit user-initiated export/share, build/version context in reports, bounded progress feedback, and content-hash deduplication. For Rust Craft, diagnostics should remain opt-in for export, redact sensitive data, and never upload automatically.

### 3.6 Build and toolchain observations

The reviewed project uses .NET SDK 9.0.312, Android workload, Android SDK, JDK 17, and a custom Mono runtime with reflection behavior required by Harmony. Its build guide reports machine-specific development build times; these are not transferable performance guarantees.

The latest release endpoint reported version 2.2.0, while the root README badge/content appeared older. Treat release metadata and source-tree version as separate evidence and pin the exact ref used for any future comparison.

## 4. Implementation cautions

- GPL-3.0 is a copyleft license. Do not copy/adapt source into Rust Craft without an explicit decision about the resulting license, source-distribution obligations, and compatibility with the project's release model.
- Do not copy the custom Mono runtime, Harmony patches, Stardew assembly rewriting, game Activity hooks, or Stardew asset extraction rules.
- A helper that normalizes path separators is not a complete archive-path security policy. Our importer must independently reject absolute paths, traversal, duplicate/conflicting entries, excessive expansion ratios, oversized files, and malformed manifests.
- Keep UI work off the Android main thread, but use a non-blocking dispatcher/task model with cancellation and lifecycle-safe progress updates. Do not reproduce busy-wait UI-thread synchronization patterns.
- A failed preparation should leave the previous known-good state intact; use staging and atomic activation instead of partially replacing active data.

## 5. Adoption map for Rust Craft Mobile

| Priority | Concept | Our destination | Decision |
|---|---|---|---|
| P0 | Package record with base/split APK metadata | Android package bridge | Adopt the model; independently prove Minecraft access on Android 13 |
| P1 | Version/status panel and preparation state | Launcher/setup UI | Adopt concept |
| P1 | Background jobs with progress, cancellation and partial-failure summary | Android task coordinator | Adopt concept; implement lifecycle-safe |
| P1 | Manifest-based mod list and JSON editor | Mod Manager | Adapt to our own schemas; no SMAPI manifest compatibility claim |
| P1 | Local logs and explicit export/share | Developer Diagnostics | Adopt privacy-preserving principles |
| P2 | Content-addressed/versioned preparation cache | Resource Loader | Improve on the reference with hashes, staging and atomic publication |
| Excluded | Mono/Harmony game patching, Stardew assembly rewriting, Stardew-specific runtime hooks | None | Not applicable to Rust + Bevy |
| Excluded by default | Arbitrary native mod libraries | None | Retain JSON + sandboxed Rhai model |

## 6. Source links

- [Repository](https://github.com/NRTnarathip/SMAPI-Android-Launcher)
- [Reviewed commit](https://github.com/NRTnarathip/SMAPI-Android-Launcher/commit/85613ac84222ca57dcb6283cc7ebe88bc53ebe7a)
- [Build guide](https://github.com/NRTnarathip/SMAPI-Android-Launcher/blob/master/Launcher/docs/building.md)
- [Game package detection](https://github.com/NRTnarathip/SMAPI-Android-Launcher/blob/master/Launcher/Tool/GameApkTool.cs)
- [Asset preparation](https://github.com/NRTnarathip/SMAPI-Android-Launcher/blob/master/Launcher/Game/GameAssetManager.cs)
- [Mod installer](https://github.com/NRTnarathip/SMAPI-Android-Launcher/blob/master/Launcher/UI/ModInstaller.cs)
- [License](https://github.com/NRTnarathip/SMAPI-Android-Launcher/blob/master/LICENSE)
