Noxglow 0.1.11: YouTube videos stop zooming in so much.

## Fixed

- YouTube videos in the background are enlarged by 8% instead of 25%, so you see more of the picture and low-resolution clips look a little better.
- Old clips that are narrower than your screen fill it, instead of leaving black bars on the sides.
- The YouTube buttons and logo no longer flash when a video appears. The video takes one more second to show up.
- The background no longer goes blank between songs when the next cover fails to load.

## Installing on Windows

- Download `Noxglow_x.y.z_x64-installer.exe`. `-setup.exe` is the same file and exists for the updater.
- It has no Authenticode signature, so SmartScreen may say "Windows protected your PC". Click "More info", then "Run anyway".
- If an older version does not find this update, install it by hand once.

## macOS and Linux

- Packages for macOS (`.dmg`, Apple Silicon) and Linux (`.deb`, `.rpm` and `.AppImage`). They are built in CI and have had less hands-on testing than Windows.

## Known

- Recording the lyrics video needs ffmpeg installed; the app tells you if it is missing.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
