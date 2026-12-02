# Phase 3D — Resource Pack Import Pipeline Plan

## Status

Planning and implementation-gate document. The platform-neutral ZIP, manifest, and PNG validation layer is implemented on Draft PR #20. No Android document picker, filesystem staging, GPU upload, or production renderer changes are included in that PR.

## Goal

Define a safe, bounded import path for user-provided resource packs that the user is authorized to use. The first implementation target is a documented, app-owned import flow for compatible ZIP-based packs and a clearly scoped `.mcpack` compatibility layer. Compatibility must be demonstrated with openly licensed, user-created, or otherwise authorized test packs.

This project will not extract assets from the Minecraft Play Store APK, bypass Android storage/package protections, access private app data, or redistribute proprietary game assets. Installed-package integration is out of scope unless a documented, permitted Android interface and the user's rights explicitly support it.

## Proposed pipeline

1. **User selection** — Android Storage Access Framework (SAF) document picker; accept only a user-selected document URI. Do not enumerate shared storage or installed packages.
2. **Input staging** — copy the selected stream into app-private temporary storage with a strict compressed-byte limit; handle cancellation and I/O errors. Enforce the byte limit while reading, not only from provider metadata.
3. **Archive inspection** — inspect central-directory metadata before extraction; reject absolute paths, traversal, duplicate normalized paths, symlinks, unsupported/encrypted entries, excessive entry counts, oversized individual entries, and excessive aggregate uncompressed size.
4. **Manifest validation** — parse bounded JSON; validate schema/version, pack identity, declared capabilities, and normalized relative resource paths. Unknown required features fail closed.
5. **Image validation** — initially support PNG only; enforce dimensions, decoded RGBA byte limits, aggregate decoded-memory limits, and deterministic error reporting.
6. **Catalog construction** — map validated logical resource IDs to immutable CPU-side image records. Keep GPU handles out of the platform-neutral catalog.
7. **Renderer handoff** — later phase only: build the selected GPU representation on the client side, preserve greedy-mesh tile-repeat UV semantics, and atomically swap a fully validated catalog.
8. **Fallback and rollback** — retain the built-in resource set; failed import or reload must leave the previous active catalog intact.
9. **Observability** — report pack ID, validation outcome, bounded error codes, and resource counts; do not log file contents or sensitive document paths.

## Current enforced parser limits

The following values match the current implementation proposed in Draft PR #20. They are deliberately more conservative than the earlier planning targets and remain subject to target-device measurements.

- Compressed in-memory archive: 32 MiB maximum.
- Archive entries: 2,048 maximum.
- Single uncompressed entry: 8 MiB maximum.
- Aggregate uncompressed data: 64 MiB maximum.
- Manifest JSON: 256 KiB maximum.
- PNG input: 4 MiB maximum per image.
- PNG dimensions: 512 × 512 maximum per image.
- Decoded RGBA image: 1 MiB maximum per image.
- Aggregate decoded image data: 16 MiB maximum.
- Decoded textures: 512 maximum.

The limits are enforced by the validator implementation, not inferred from archive metadata alone. Do not increase them without device-memory evidence and updated boundary tests.

## Android Activity / SAF integration gate

The current Android build uses Bevy 0.15 with the `android-native-activity` feature and a `cargo-apk` build path. Do not assume a Rust JNI call alone provides a complete SAF result lifecycle.

Bevy's 0.14-to-0.15 migration guide explains that GameActivity became the default and that `cargo-apk` is not compatible with GameActivity; projects retaining NativeActivity must explicitly enable the NativeActivity feature. Android's NativeActivity is an Activity subclass, while SAF selection is initiated with an Android Intent and the selected document is returned to the calling Activity.

Before implementing the importer, run a separate Android bridge spike that proves all of the following on the target device:

1. The app can launch `ACTION_OPEN_DOCUMENT` with an appropriate ZIP-compatible MIME filter and `CATEGORY_OPENABLE`.
2. The app receives the selected `content://` URI through a supported Activity result callback, and cancellation is handled.
3. The URI is opened only through the granted `ContentResolver` read permission; no broad storage permission is requested.
4. The selected stream is copied with a hard byte cap and deterministic handling of I/O failure.
5. Returning from the picker preserves normal Bevy rendering, touch input, joystick, camera, and jump behavior.
6. Normal and Developer APK variants both build and pass the same smoke test.

Evaluate a small custom Android Activity wrapper / NativeActivity subclass with an explicit JNI callback as one possible route. Do not commit to that design until the build packaging, manifest, callback lifecycle, and device smoke test are demonstrated. If the wrapper requires changing to GameActivity or a Gradle-based Android shell, treat that as a separate architecture decision and regression-tested PR; do not silently migrate the existing app.

## Compatibility boundaries

- Do not assume every Minecraft Bedrock pack format, manifest version, texture layout, or block-state definition is supported.
- Start with a narrow, documented schema and a small set of explicit texture mappings.
- Treat unsupported features as visible validation errors rather than silently guessing.
- Test only with synthetic fixtures and packs whose use is authorized.
- Do not implement scripts, executable content, or arbitrary code in imported packs.

## Required test matrix

- Valid minimal archive and valid PNG.
- Malformed/truncated archive and malformed JSON.
- Absolute paths, traversal paths, separator normalization, duplicate normalized paths.
- Symlinks, encrypted/unsupported entries, duplicate archive names, and directory entries with payload.
- Entry-count, compressed-size, uncompressed-size, image-dimension, per-image, and aggregate-memory limits.
- Forged archive metadata and streaming counter enforcement.
- SAF cancellation, permission denial, revoked URI access, and I/O failure during staging.
- Failed import leaves active catalog unchanged.
- Successful import followed by rollback to built-in resources.
- Android SAF URI access on the target API level.
- Device memory and load-time measurements on the target Adreno 640 device.
- Touch/rendering regression checks after returning from the document picker.

## Delivery sequence

- **3D.1:** parser and archive-security design review with synthetic tests.
- **3D.2:** platform-neutral bounded ZIP reader, manifest validation, and bounded PNG decode (Draft PR #20).
- **3D.3a:** isolated Android SAF Activity/JNI bridge feasibility spike; no resource activation.
- **3D.3b:** bounded SAF stream staging adapter, only after 3D.3a passes.
- **3D.4:** CPU catalog creation and transactional reload.
- **3D.5:** renderer integration only after GPU strategy evidence is complete.

## Acceptance criteria

- No APK/package extraction or private storage access.
- No unbounded archive, stream, or image allocation.
- No path traversal or duplicate-path ambiguity.
- Failed import cannot corrupt the active resource catalog.
- All parser and archive tests pass.
- Target-device import succeeds with an authorized test pack and stays within measured memory/time budgets.
- Normal and Developer app modes remain unchanged until a separately reviewed integration PR is approved.
