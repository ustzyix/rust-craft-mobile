# Phase 3D — Resource Pack Import Pipeline Plan

## Status

Planning document only. No runtime importer, filesystem access, Android document picker, archive extraction, GPU upload, or production renderer changes are included in this phase.

## Goal

Define a safe, bounded import path for user-provided resource packs that the user is authorized to use. The first implementation target is a documented, app-owned import flow for compatible ZIP-based packs and a clearly scoped `.mcpack` compatibility layer. Compatibility must be demonstrated with openly licensed, user-created, or otherwise authorized test packs.

This project will not extract assets from the Minecraft Play Store APK, bypass Android storage/package protections, access private app data, or redistribute proprietary game assets. Installed-package integration is out of scope unless a documented, permitted Android interface and the user's rights explicitly support it.

## Proposed pipeline

1. **User selection** — Android Storage Access Framework (SAF) document picker; accept only a user-selected document URI. Do not enumerate shared storage or installed packages.
2. **Input staging** — copy the selected stream into an app-private temporary file with a strict compressed-byte limit; handle cancellation and I/O errors.
3. **Archive inspection** — inspect central-directory metadata before extraction; reject absolute paths, traversal, duplicate normalized paths, unsupported/encrypted entries, excessive entry counts, oversized individual entries, and excessive aggregate uncompressed size.
4. **Manifest validation** — parse bounded JSON; validate schema/version, pack identity, declared capabilities, and normalized relative resource paths. Unknown required features fail closed.
5. **Image validation** — initially support PNG only; enforce dimensions, decoded RGBA byte limits, aggregate decoded-memory limits, and deterministic error reporting.
6. **Catalog construction** — map validated logical resource IDs to immutable CPU-side image records. Keep GPU handles out of the platform-neutral catalog.
7. **Renderer handoff** — later phase only: build the selected GPU representation on the client side, preserve greedy-mesh tile-repeat UV semantics, and atomically swap a fully validated catalog.
8. **Fallback and rollback** — retain the built-in original placeholder resource set; failed import or reload must leave the previous active catalog intact.
9. **Observability** — report pack ID, validation outcome, bounded error codes, and resource counts; do not log file contents or sensitive document paths.

## Initial conservative limits (subject to tests)

- Compressed staged archive: 32 MiB maximum.
- Archive entries: 2,048 maximum.
- Single uncompressed entry: 8 MiB maximum.
- Aggregate uncompressed data: 64 MiB maximum.
- Manifest JSON: 256 KiB maximum.
- PNG dimensions: 1,024 × 1,024 maximum per image.
- Decoded image aggregate: 32 MiB maximum.
- Reject arithmetic overflow and compression-ratio abuse; enforce streaming byte counters rather than trusting archive metadata alone.

These are initial engineering caps, not claims about compatibility with every pack. Limits may be reduced based on target-device memory measurements.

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
- Encrypted/unsupported entries and duplicate archive names.
- Entry-count, compressed-size, uncompressed-size, image-dimension, and aggregate-memory limits.
- Forged archive metadata and streaming counter enforcement.
- Cancellation and I/O failure during staging.
- Failed import leaves active catalog unchanged.
- Successful import followed by rollback to built-in resources.
- Android SAF URI access on the target API level.
- Device memory and load-time measurements on the target Adreno 640 device.

## Delivery sequence

- 3D.1: parser and archive-security design review with synthetic tests.
- 3D.2: platform-neutral bounded ZIP reader and manifest validation.
- 3D.3: SAF staging adapter, isolated behind Android-specific code.
- 3D.4: catalog creation and transactional reload.
- 3D.5: renderer integration only after GPU strategy evidence is complete.

## Acceptance criteria

- No APK/package extraction or private storage access.
- No unbounded archive or image allocation.
- No path traversal or duplicate-path ambiguity.
- Failed import cannot corrupt the active resource catalog.
- All parser and archive tests pass.
- Target-device import succeeds with an authorized test pack and stays within measured memory/time budgets.
- Normal and Developer app modes remain unchanged until a separately reviewed integration PR is approved.
