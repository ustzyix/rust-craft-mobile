# Phase 3C — Android Overlay Rendering Stability

Status: INVESTIGATION PLAN — issue reproduced by user across all three APK variants; root cause not yet isolated  
Date: 2026-12-02  
Scope: Android 13 target device, Bevy 0.15, winit/NativeActivity, Vulkan presentation

## 1. Observed behavior

The user reports:
- Normal APK: green flicker / green image corruption appears when another app is displayed over Rust Craft.
- Developer APK: same symptom.
- GPU Diagnostic APK: same symptom.
- Reproduction example: open YouTube Picture-in-Picture over the running game.
- With no other app/window overlaying the game, rendering appears normal.

This is cross-build evidence from one target device and one reported overlay scenario. It does not establish that all Android devices or all overlay types are affected.

## 2. Initial assessment

Because the symptom is shared by Normal, Developer, and GPU Diagnostic builds, it should not initially be attributed to the GPU diagnostic's atlas shader or texture-array shader. The three builds share the Android application shell and much of the Bevy/wgpu/winit/Vulkan presentation path.

Candidate areas, in investigation order:
1. Android window lifecycle and visibility/focus transitions while PiP is shown.
2. Vulkan surface and swapchain lifecycle, including resize / surface reconfiguration / present behavior.
3. Bevy/winit handling of Android app lifecycle and window events.
4. Device GPU driver / Android compositor interaction.
5. Renderer-specific shader or texture defects only if evidence shows the corruption is present in rendered content before composition.

The configured primary window on main uses Bevy `WindowMode::BorderlessFullscreen(MonitorSelection::Primary)`. This is a useful configuration point to review, but is not proven to be the cause. Do not change window mode as an unverified workaround.

## 3. Guardrails

- Keep this investigation isolated from `main` and production renderer code.
- Do not change Atlas vs Texture Array selection based on this symptom.
- Do not disable Picture-in-Picture, overlays, notifications, or Android system features as a product workaround without evidence and explicit review.
- Do not alter Normal/Developer/GPU Diagnostic behavior until a reproducible fix is identified.
- Preserve the existing full-screen/touch-control behavior.
- Do not claim a fix from CI alone; this requires physical-device validation.
- Keep PR #22 and its GPU sampling acceptance gate independent.

## 4. Reproduction protocol

Use the same device, orientation, scene, and APK build for each run. Record the build SHA and device/OS details.

| Case | Procedure | Expected observation |
|---|---|---|
| A — baseline | Launch game; no overlay for 60 seconds | No green flicker/corruption |
| B — PiP active | Open YouTube PiP over the game for 60 seconds | Record onset, affected region, cadence |
| C — PiP enter/exit | Enter PiP, dismiss it, repeat 5 times | Record whether corruption begins or persists after transitions |
| D — app switch | Switch to another app and return to game | Record recovery, black/green frames, freeze |
| E — orientation | Repeat baseline and PiP in portrait and landscape if supported | Identify orientation dependence |
| F — alternate overlay | If available, test a non-video floating window | Distinguish PiP/video path from generic overlay |
| G — recovery | Remove overlay and wait 30 seconds | Confirm whether rendering recovers without app restart |

Do not run all cases simultaneously; isolate one variable at a time.

## 5. Evidence to collect

### User-visible evidence
- Short screen recording showing baseline, PiP activation, corruption, and PiP dismissal.
- Whether green corruption covers the whole frame, only the area behind PiP, or appears as intermittent horizontal/rectangular regions.
- Whether audio/game simulation continues and whether touch controls remain responsive.
- Whether the image recovers immediately when PiP is dismissed.

### Developer diagnostics
The current app-specific tracing log is useful for Bevy/wgpu events but is not system-wide Logcat and cannot guarantee capture of native driver/compositor messages. For a diagnostic build, collect:
- app lifecycle / focus / window-size events where Bevy exposes them;
- wgpu surface configuration and present-related warnings/errors;
- device-lost / surface-lost / swapchain recreation events;
- timestamps correlated with PiP enter/exit.

If app tracing does not expose Android lifecycle transitions, use an externally collected Android bug report or filtered Logcat from a developer workstation, with the user's consent. Do not imply the app can read other apps' logs.

## 6. Investigation sequence

1. Inspect the exact Bevy 0.15 / winit Android lifecycle path and current window configuration.
2. Determine whether PiP causes window size, scale factor, visibility, focus, or surface changes on this device.
3. Correlate user-visible corruption with app/wgpu diagnostics and, if available, system Logcat.
4. Build a minimal isolated experiment on a branch: lifecycle event logging only, with no rendering behavior changes.
5. If evidence points to swapchain/window reconfiguration, create a separate narrowly scoped candidate fix and document the hypothesis.
6. Build all affected APK variants and perform the full device reproduction protocol.
7. Accept only if repeated PiP enter/exit and app-switch tests show no green flicker, no persistent corruption, no crash/freeze, and normal full-screen/touch behavior.

## 7. Exit criteria

- Root cause is supported by correlated evidence, or the remaining uncertainty is explicitly documented.
- Any candidate fix is isolated, reviewed, exact-head CI verified, and tested on the target device.
- Normal, Developer, and GPU Diagnostic variants are all checked.
- Baseline rendering, touch input, and recovery after overlay dismissal remain correct.
- No production change or merge occurs without the user's explicit approval.

## 8. Current conclusion

The issue is a confirmed cross-build overlay-triggered rendering symptom on the user's device. The responsible layer is not yet proven. Android lifecycle / Vulkan surface-swapchain / compositor interaction is the leading investigation area; Borderless Fullscreen is a configuration to inspect, not an established root cause.
