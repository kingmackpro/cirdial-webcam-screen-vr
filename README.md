<p align="center">
  <img src="https://raw.githubusercontent.com/luohoa97/cordial/main/packaging/banner.svg" alt="Cordial" width="460">
</p>

# Cordial — webcam VR integration fork

This is a fork of [Cordial](https://github.com/luohoa97/cordial), a Linux
runtime for Roblox's official Android client. It preserves the upstream
project's architecture and license (**GPL-3.0-or-later**) while exploring
webcam-driven VR input.

## Goal

Connect the separate [cam-screen-vr](https://github.com/kingmackpro/cam-screen-vr)
tracking project to Cordial's existing experimental VR path, so a webcam can
supply head and controller tracking without a physical VR headset.

## Architecture

The current Cordial VR path runs Roblox's Meta Quest Android build and sends
its OpenXR calls through the host OpenXR loader to a selected OpenXR runtime.
The intended integration is:

```text
cam-screen-vr (camera + pose estimation)
        |
        | local tracking protocol (poses, buttons, timestamps)
        v
webcam OpenXR runtime (new component)
        |
        | OpenXR API
        v
Cordial -> Roblox Quest build
```

The webcam OpenXR runtime is a separate process/library implementing the
OpenXR runtime contract. It should expose an OpenXR runtime manifest and
provide at minimum an HMD view pose, predicted display timing, and two
controller action/space poses. The tracking bridge must handle coordinate
conversion, calibration, smoothing, confidence/loss-of-tracking, and neutral
controller states on disconnect.

## Important constraints

- This does **not** make Sober a VR client. Cordial's current VR mode is the
  target because it already has a Quest-build/OpenXR path.
- Cordial's VR setup currently expects a Roblox Meta Quest build supplied by
  the user and an OpenXR runtime. A webcam runtime can replace the tracking
  provider, but it does not remove that Quest-build requirement.
- A webcam does not provide stereoscopic displays or real depth by itself.
  The initial goal is simulated head/controller tracking on a normal monitor;
  the runtime/display path may need additional work to present a useful
  screen-based VR view.
- The Quest build and VR path are experimental. Test with an alternate Roblox
  account and understand Roblox's terms and account risks before use.
- Never patch or inject into Roblox. Keep all integration at the documented
  OpenXR runtime boundary.

## Development status

- [x] Cordial fork created.
- [x] Existing Quest/OpenXR architecture inspected.
- [ ] Define a stable local tracking protocol with cam-screen-vr.
- [ ] Implement a minimal virtual OpenXR runtime.
- [ ] Validate runtime discovery and HMD pose using an OpenXR conformance/test app.
- [ ] Connect Cordial to the virtual runtime.
- [ ] Add two controller poses and input actions.
- [ ] Build a practical monitor-based view/presentation mode.

## Upstream

- Original project: https://github.com/luohoa97/cordial
- Cordial VR documentation: https://github.com/luohoa97/cordial/blob/main/docs/vr.md
- OpenXR specification: https://registry.khronos.org/OpenXR/specs/1.1/html/xrspec.html
- Webcam tracker: https://github.com/kingmackpro/cam-screen-vr

This fork is an independent experimental project and is not affiliated with
Roblox Corporation or the Cordial maintainers.
