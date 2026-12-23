Noxglow 0.1.9: the same player, using a lot less of your computer.

## Changed

- Windows: when other windows cover the player completely, it stops drawing until you can see it again. In our test with music and lyrics open, CPU went from 79% to 18% of one core and memory from 514 to 345 MB.
- With the player in view, open lyrics need fewer graphics layers and less CPU.
- In Balanced quality, the default, lyrics and the cover glow draw at 30 fps. Pick Full in Settings, Performance to keep them at your frame rate cap.
- Windows: all Noxglow windows share one browser process, which saves memory.

## Installing on Windows

- Download `Noxglow_x.y.z_x64-installer.exe`. `-setup.exe` is the same file and exists for the updater.
- It has no Authenticode signature, so SmartScreen may say "Windows protected your PC". Click "More info", then "Run anyway".
- If an older version does not find this update, install it by hand once.

## macOS and Linux

- Packages for macOS (`.dmg`, Apple Silicon) and Linux (`.deb`, `.rpm` and `.AppImage`). They are built in CI and have had less hands-on testing than Windows.

## Known

- Recording the lyrics video needs ffmpeg installed; the app tells you if it is missing.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
