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
The intended tracking path is:

```text
cam-screen-vr (camera + pose estimation)
        |
        | local UDP tracking protocol (poses, landmarks, buttons)
        v
webcam tracking bridge
        |
        | OpenXR tracking/input interface
        v
OpenXR runtime -> Cordial -> Roblox Quest build
```

The first transport milestone is implemented in the companion
[cam-screen-vr repository](https://github.com/kingmackpro/cam-screen-vr):
`webcamvr --stream` sends versioned JSON datagrams to `127.0.0.1:4242`.
Cordial now has an opt-in, non-blocking receiver that detects fresh packets
during XR view location. It currently confirms transport only; it does not
inject headset or controller poses yet. See
[docs/webcam-tracking.md](docs/webcam-tracking.md).

## Monitor output: already partly implemented

Cordial already has an XR mirror in
`crates/cordial-runtime/src/android/xr_mirror.rs`. It copies the rendered
left-eye image into the ordinary game window's swapchain and presents that
image on the desktop. So we do **not** need to invent a VR-video-to-screen
converter for the first milestone: the existing left-eye mirror supplies a
normal monitor view. A later presentation mode can improve this with
side-by-side comparison, crop/scale controls, or a head-tracked virtual window.

A single left-eye image is a monitor mirror, not a reconstructed
stereoscopic-to-monoscopic perspective. It does not recover depth or create a
new viewpoint.

## Important constraints

- This does **not** make Sober a VR client. Cordial's current VR mode is the
  target because it already has a Quest-build/OpenXR path.
- Cordial's VR setup currently expects a Roblox Meta Quest build supplied by
  the user and an OpenXR runtime. A webcam tracking provider can replace the
  physical headset's pose source, but it does not remove that Quest-build
  requirement.
- A webcam does not provide metric depth by itself. The bridge needs
  calibration, coordinate conversion, smoothing, prediction and explicit
  loss-of-tracking handling.
- The Quest build and VR path are experimental. Test with an alternate Roblox
  account and understand Roblox's terms and account risks before use.
- Keep integration at the OpenXR/runtime boundary. Do not patch or inject into
  Roblox.

## Development status

- [x] Cordial fork created.
- [x] Existing Quest/OpenXR architecture inspected.
- [x] Confirmed Cordial already mirrors the left-eye render to its desktop window.
- [x] Companion project publishes versioned local UDP tracking packets.
- [x] Cordial has a non-blocking receiver and packet-schema tests.
- [ ] Feed calibrated webcam head pose into the OpenXR view/space path.
- [ ] Add left/right controller poses and action states.
- [ ] Test runtime behaviour with Cordial's simulated-HMD setup.
- [ ] Tune monitor presentation and head-tracked Screen Window mode.

## Upstream

- Original project: https://github.com/luohoa97/cordial
- Cordial VR documentation: https://github.com/luohoa97/cordial/blob/main/docs/vr.md
- OpenXR specification: https://registry.khronos.org/OpenXR/specs/1.1/html/xrspec.html
- Webcam tracker: https://github.com/kingmackpro/cam-screen-vr

This fork is an independent experimental project and is not affiliated with
Roblox Corporation or the Cordial maintainers.
