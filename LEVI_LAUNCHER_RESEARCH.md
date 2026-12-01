# LeviLauncher-Android Research

Last reviewed: 2026-12-01 (UTC)  
Repository: https://github.com/LiteLDev/LeviLauncher-Android  
Reviewed upstream ref: `main`  
Reviewed upstream commit: `971b6aa32c05fb4dfbad6e8c3971e7ef10b56973`  
Repository license reported by GitHub: Apache-2.0

## 1. Executive conclusion

LeviLauncher-Android is a useful implementation reference for Android-side Minecraft Bedrock package/runtime management, resource-pack workflows, and Bedrock world-data tooling. The reviewed repository **does contain some Mojang-namespaced Java source for the Android platform/integration layer**, including classes under `com.mojang.minecraftpe`. However, the reviewed files do not provide evidence that the Bedrock native game engine source (the actual game engine implementation) is included.

The project should be treated as a launcher and integration reference, not as a reusable Minecraft game engine. The `minecraft/` Gradle module includes Java platform glue under `com.mojang.minecraftpe` and `com.mojang.android`, alongside Microsoft/Xbox/PlayFab-related source and SDK integration. The module namespace and Mojang package names alone do not establish that the native game engine source is present.

For Rust Craft Mobile, reuse the architectural lessons first. Do not copy source files, native libraries, or game-specific runtime hooks until file-level provenance, third-party notices, and license compatibility have been reviewed.

## 2. Repository and source areas reviewed

The upstream default branch was `main`, at commit `971b6aa32c05fb4dfbad6e8c3971e7ef10b56973` when checked.

| Area | Reviewed path | Finding |
|---|---|---|
| Android game package handling | `app/src/main/java/org/levimc/launcher/core/minecraft/GamePackageManager.kt` | Discovers installed/imported package metadata, enumerates base/split APK paths, prepares native libraries, and creates an AssetManager |
| Mojang Android platform glue | `minecraft/src/main/java/com/mojang/minecraftpe/` | Contains Java Android-facing classes such as `MainActivity`, platform abstractions, store interfaces, and package-source interfaces/stubs; this is not proof of Bedrock native engine source |
| Runtime preparation | `app/src/main/java/org/levimc/launcher/core/minecraft/MinecraftRuntimePreparer.kt` | Orchestrates game runtime preparation, version metadata, native dependencies, and launch parameters |
| Launch integration | `app/src/main/java/org/levimc/launcher/core/minecraft/MinecraftLauncher.java` | Builds ApplicationInfo-like metadata for imported game versions and split APKs |
| Resource-pack management | `app/src/main/java/org/levimc/launcher/core/content/ResourcePackManager.java` | Lists, validates, imports, exports, transfers, and deletes resource/behavior/skin pack directories |
| Native mod loading | `app/src/main/java/org/levimc/launcher/core/mods/ModNativeLoader.java` | Prepares and loads native `.so` mods into the launcher/game runtime; this is not the Rust Craft Mobile mod architecture |
| World data JNI | `app/src/main/cpp/worldtools/WorldJni.cpp` | JNI bridge around NBT parsing and LevelDB operations, with input limits and structural validation |
| Native world tools build | `app/src/main/cpp/worldtools/CMakeLists.txt` | Builds NBT, BinaryStream, LevelDB, Snappy, and Zstandard components |

## 3. Key technical findings

### 3.1 Base APK and split APK handling

`GamePackageManager.collectApkFiles()` collects `sourceDir` and split paths from Android package metadata. For an installed game it uses `sourceDir` and `splitPublicSourceDirs`; for imported package versions it uses the version's `sourceDir` and `splitSourceDirs`.

The same class creates an `AssetManager` and reflectively invokes `AssetManager.addAssetPath(String)` for the base APK, split APKs, and the launcher's own package resources.

**Transferable lesson:** model a game installation as a set of package parts, not as one APK. Keep package discovery, split enumeration, archive/resource access, and version metadata behind a small Android bridge with explicit error states.

**Not yet proven for Rust Craft Mobile:** that Android 13 on the target device allows our app to discover `com.mojang.minecraftpe` and read every required base/split resource path. Package visibility, UID permissions, Android API behavior, and asset-pack delivery still require an isolated device experiment. Do not assume that PackageManager discovery implies unrestricted APK access.

### 3.2 Runtime library preparation

The launcher extracts selected native libraries from package APKs or native library directories into a version-specific cache, verifies copied sizes, stages files before publishing, and marks prepared files read-only. Runtime preparation is tightly coupled to launching the original Bedrock game.

**Transferable lesson:** version-aware cache manifests, staged writes, integrity checks, read-only cache outputs, and clear preparation diagnostics are useful general engineering patterns.

**Do not port:** game library extraction lists, native library injection, fake ApplicationInfo launch tricks, game process hooks, or runtime patching. Rust Craft Mobile is an independent Rust/Bevy engine and should not load or patch the Minecraft game engine.

### 3.3 Resource-pack lifecycle

`ResourcePackManager.java` maintains separate resource, behavior, and skin pack directories. It scans directories, checks `manifest.json`, caches metadata, and supports import/export/transfer/delete operations through archive utilities.

**Transferable lesson:** use a pack lifecycle with manifest validation, explicit pack type, metadata cache invalidation, import/export, deterministic discovery, and actionable diagnostics.

For Rust Craft Mobile, implement a narrower first milestone: safe `.mcpack` archive inspection, manifest/schema validation, file-path normalization, size/compression limits, and an import preview. Do not execute pack scripts or apply game content until schemas and permissions are defined.

### 3.4 World data and NBT/LevelDB

The native `worldtools` module contains a JNI bridge using NBT and LevelDB-related libraries. The reviewed NBT guard includes bounds such as a 64 MiB record limit, maximum nesting depth, and maximum node/list counts. This is a useful example of defensive parsing around untrusted or corrupted world data.

**Transferable lesson:** separate world-format parsing from game simulation; validate sizes, nesting, element counts, duplicate keys, and malformed/truncated data before allocating large structures.

This may inform a later Rust world-import/export tool. It does not mean our current in-memory `VoxelWorld` is Bedrock-world compatible. A compatibility specification and fixtures for the supported Bedrock version are required before implementing conversion.

### 3.5 Native mods are not our mod system

`ModNativeLoader.java` stages and loads native `.so` modules and initializes them in the launcher/game runtime. This differs materially from the approved Rust Craft Mobile direction: declarative JSON content plus a capability-limited Rhai interpreter.

Do not adopt arbitrary native `.so` loading as the default mod mechanism. Keep mod scripts sandboxed, versioned, resource-bounded, and without unrestricted filesystem/network/process/JNI access.

## 4. License and provenance notes

GitHub reports the repository's top-level license as Apache-2.0. The repository also bundles third-party components with separate notices. The reviewed `app/src/main/assets/worldtools/NOTICE.txt` identifies:

| Component | Notice/license identified upstream |
|---|---|
| GlacieTeam NBT | MPL-2.0 |
| GlacieTeam BinaryStream | MPL-2.0 |
| Falcon-MC LevelDB | BSD-3-Clause |
| Google Snappy | BSD-3-Clause |
| Zstandard | BSD-3-Clause |
| zlib | Android-provided zlib license |

The reviewed `NOTICE-levimc-kit.txt` identifies LeviMC pixel sprites as MIT-licensed.

The Mojang-namespaced Java files inspected (including `MainActivity.java`, `Platform.java`, `Store.java`, and `PackageSource.java`) do not establish a clear reuse grant merely by appearing in this repository. Treat their provenance and applicable rights as unresolved; do not copy or adapt them unless their original source and license are independently established.

These notices are a starting point, not a complete legal clearance. Before any code reuse, inspect the exact file, copyright headers, vendored source, modifications, notices, dependency versions, and applicable license obligations. Preserve notices and source-offer obligations where applicable. No Mojang source or proprietary game assets should be copied into Rust Craft Mobile.

## 5. Recommended adoption map for Rust Craft Mobile

| Priority | Concept | Destination in our architecture | Decision |
|---|---|---|---|
| P0 | Base/split package inventory and explicit capability results | Android integration bridge | Design reference only; verify on Android 13 first |
| P0 | Bounded read-only resource access and source provenance | Resource Loader | Adopt principles; implement independently |
| P1 | Version-specific cache manifests and staged writes | Resource/cache subsystem | Adopt pattern where needed |
| P1 | Resource-pack manifest/type/import lifecycle | Mod and content manager | Adopt concepts; define our own schemas |
| P2 | Defensive NBT parsing and world-format tooling | World persistence/import tools | Research only until format compatibility is specified |
| Excluded by default | Native `.so` game mods, fake game ApplicationInfo, game runtime injection | None | Do not adopt for the independent Rust/Bevy engine |

## 6. Android 13 proof plan

Before implementing a production Bedrock resource loader, create an isolated, non-production experiment that records only metadata and access outcomes:

1. Declare the required package visibility query and test PackageManager resolution for `com.mojang.minecraftpe`.
2. Record whether the package is installed and the reported version, `sourceDir`, and split path count. Do not log personal or unrelated package data.
3. Test read-only metadata access to the base/split APKs using platform-supported APIs.
4. Test opening a small, known, non-sensitive archive entry or resource only if access is permitted and the user has the relevant rights.
5. Test missing package, missing split, updated package, denied access, malformed archive, and resource-not-found paths.
6. Treat the Mojang-namespaced Java platform glue in LeviLauncher as third-party code of unresolved provenance until the upstream source and rights are confirmed; do not port it into our app.
7. Keep original APKs immutable. Do not extract proprietary content into Git, CI artifacts, or distributed APKs.
8. Record Android API level, device/ABI, result, exception category, and exact app commit.

A successful package lookup alone is not a pass for resource access. Each capability must be verified separately.

## 7. Relationship to the other reference projects

- **Starling / Horizon:** conceptual reference for Rust voxel engine, meshing, rendering, and client-side interaction; code reuse remains subject to its PolyForm Shield and additional terms review.
- **SMAPI-Android-Launcher:** conceptual reference for Android launcher lifecycle and game/runtime management; it targets Stardew Valley + SMAPI and its GPL-3.0/.NET/Mono implementation is not a Bedrock resource-access proof.
- **LeviLauncher-Android:** conceptual reference for Bedrock package/split handling, resource-pack lifecycle, and world-data tools; its game-specific runtime and native-mod loader are not our engine architecture.

## 8. Source links

- [Repository](https://github.com/LiteLDev/LeviLauncher-Android)
- [Reviewed upstream commit](https://github.com/LiteLDev/LeviLauncher-Android/commit/971b6aa32c05fb4dfbad6e8c3971e7ef10b56973)
- [Mojang Android MainActivity.java](https://github.com/LiteLDev/LeviLauncher-Android/blob/main/minecraft/src/main/java/com/mojang/minecraftpe/MainActivity.java)
- [Mojang PackageSource.java](https://github.com/LiteLDev/LeviLauncher-Android/blob/main/minecraft/src/main/java/com/mojang/minecraftpe/packagesource/PackageSource.java)
- [GamePackageManager.kt](https://github.com/LiteLDev/LeviLauncher-Android/blob/main/app/src/main/java/org/levimc/launcher/core/minecraft/GamePackageManager.kt)
- [MinecraftRuntimePreparer.kt](https://github.com/LiteLDev/LeviLauncher-Android/blob/main/app/src/main/java/org/levimc/launcher/core/minecraft/MinecraftRuntimePreparer.kt)
- [ResourcePackManager.java](https://github.com/LiteLDev/LeviLauncher-Android/blob/main/app/src/main/java/org/levimc/launcher/core/content/ResourcePackManager.java)
- [ModNativeLoader.java](https://github.com/LiteLDev/LeviLauncher-Android/blob/main/app/src/main/java/org/levimc/launcher/core/mods/ModNativeLoader.java)
- [WorldJni.cpp](https://github.com/LiteLDev/LeviLauncher-Android/blob/main/app/src/main/cpp/worldtools/WorldJni.cpp)
- [World Tools NOTICE](https://github.com/LiteLDev/LeviLauncher-Android/blob/main/app/src/main/assets/worldtools/NOTICE.txt)
- [Top-level LICENSE](https://github.com/LiteLDev/LeviLauncher-Android/blob/main/LICENSE)

---

This document records engineering research, not legal advice and not proof that the target Android device grants the same access as LeviLauncher. Re-check upstream source and licenses before implementation.


## 9. Cross-reference research update — 2026-12-02

The complementary reference audits are now documented:
- [SMAPI_ANDROID_LAUNCHER_RESEARCH.md](SMAPI_ANDROID_LAUNCHER_RESEARCH.md) covers Android package/split discovery, asset preparation, launcher UX, mod management and diagnostics.
- [STARLING_RESEARCH.md](STARLING_RESEARCH.md) covers published Rust/Android architecture, touch input, resource-pack layering, diagnostics, performance and test methodology.

These projects solve different problems. SMAPI is Stardew/.NET/Mono-specific; Starling targets Java Edition 26.3; LeviLauncher is the Bedrock package/runtime integration reference. None proves that Rust Craft can read Minecraft APK resources on Android 13. That remains a separate on-device capability test.
