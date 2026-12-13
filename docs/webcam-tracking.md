# Webcam tracking bridge status

The companion tracker and this fork communicate over a local UDP stream.

## Current receiver milestone

Set this environment variable when launching a VR-enabled Cordial build:

```bash
CORDIAL_WEBCAM_UDP=127.0.0.1:4242
```

When the Quest OpenXR session calls `xrLocateViews`, Cordial drains pending
tracking datagrams and reports the first fresh sample in its log. The receiver:

- binds only when `CORDIAL_WEBCAM_UDP` is set;
- accepts only `webcamvr.tracking` protocol version 1;
- uses a non-blocking UDP socket and never waits for the camera;
- discards samples older than 250 ms;
- records tracking-loss state and the normalized head-center landmark.

This is currently a **transport/connection proof**, not yet pose injection.
It does not alter OpenXR view or controller poses. The next implementation
step is calibrated head orientation/position mapping into `xrLocateViews`,
followed by controller action-space mapping.

## Start the sender

In the `cam-screen-vr` checkout, activate its Python environment and run:

```bash
webcamvr --stream --stream-host 127.0.0.1 --stream-port 4242
```

Then start a VR-enabled Cordial build with the environment variable above.
The VR path still requires Cordial's supported Quest Roblox build and an
OpenXR runtime. The Quest build import currently expects a copy supplied by
the user from their own Quest; the webcam receiver does not remove that
requirement.

## Desktop image

The existing `android/xr_mirror.rs` copies the rendered left-eye image into
Cordial's normal desktop game window. This is the first monitor-output path:
the game is still rendered as VR, while the desktop window shows a 2D mirror.
It is not a depth reconstruction or a newly rendered monoscopic viewpoint.
