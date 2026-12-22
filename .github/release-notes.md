Noxglow 0.1.8: its own wallpapers, and a calmer time with virtual desktops on Windows.

## New

- Six Noxglow wallpapers for when nothing is playing. Ember is on from the start, also after updating. Change it in Settings, Wallpaper: "My wallpaper" brings yours back.

## Fixed

- The cover stays on screen while the song's video or the next cover loads, instead of flashing your own wallpaper.
- Windows: Noxglow is now pinned to every virtual desktop and no longer takes the focus when you switch, so the app you land on should answer to the first click.
- Windows: Noxglow no longer counts as a full screen app, which could upset a taskbar that hides itself.

## Installing on Windows

- Download `Noxglow_x.y.z_x64-installer.exe`. `-setup.exe` is the same file and exists for the updater.
- It has no Authenticode signature, so SmartScreen may say "Windows protected your PC". Click "More info", then "Run anyway".
- If an older version does not find this update, install it by hand once.

## macOS and Linux

- Packages for macOS (`.dmg`, Apple Silicon) and Linux (`.deb`, `.rpm` and `.AppImage`). They are built in CI and have had less hands-on testing than Windows.

## Known

- Recording the lyrics video needs ffmpeg installed; the app tells you if it is missing.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
