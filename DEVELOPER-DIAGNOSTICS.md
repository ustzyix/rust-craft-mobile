# Developer Diagnostics APK

The Android CI workflow produces two separate ARM64 APKs from the same source:

- Normal: `com.ustzyix.rustcraft` — diagnostics file capture is compiled out.
- Developer: `com.ustzyix.rustcraft.dev` — enables a Bevy tracing layer that appends diagnostics to an app-specific file.

## What the Developer build records

The file layer captures tracing events emitted by the application and enabled Bevy / wgpu targets, including levels, targets, event fields, renderer initialization messages, warnings, and errors. A Rust panic hook appends panic information when the process unwinds far enough to run the hook.

The log is stored at:

`Android/data/com.ustzyix.rustcraft.dev/files/diagnostics/rustcraft.log`

The file is limited to approximately 1 MiB per run; an oversized previous log is cleared at next startup. Android may restrict direct browsing of the Android/data directory on some file managers.

## Important limitations

This is an in-process diagnostic capture, not unrestricted system Logcat access. It cannot read logs belonging to other apps or privileged Android system services. It also cannot guarantee capture after a native process abort, GPU driver reset, power loss, or force-stop.

The Normal APK does not include the file-backed tracing layer or developer-only panic hook. Both variants still use Bevy's normal Android logging output.

## Build verification

The workflow verifies each APK's distinct application ID, ARM64 native library presence, and APK signature before uploading both files in the `rust-craft-android-apks` artifact.
