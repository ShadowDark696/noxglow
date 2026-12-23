Noxglow 0.1.14: the glass finally bends.

## Fixed

- Windows: glass panels now bend what is behind them at the edges. Before, they shifted the whole background and could show it twice.
- Dial, Spotlight and Vision: a big album library no longer pushes the player over the clock. The list scrolls instead.
- Party link: when you close it, your friends' page says so.

## Changed

- Party link: the page your friends open has a new design.

## Installing on Windows

- Download `Noxglow_x.y.z_x64-installer.exe`. `-setup.exe` is the same file and exists for the updater.
- It has no Authenticode signature, so SmartScreen may say "Windows protected your PC". Click "More info", then "Run anyway".
- If an older version does not find this update, install it by hand once.

## macOS and Linux

- Packages for macOS (`.dmg`, Apple Silicon) and Linux (`.deb`, `.rpm` and `.AppImage`). They are built in CI and have had less hands-on testing than Windows.

## Known

- Recording the lyrics video needs ffmpeg installed; the app tells you if it is missing.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
