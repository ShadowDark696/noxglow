Noxglow 0.1.7: new installer, folders that keep themselves up to date, and macOS and Linux packages.

## New

- Redesigned Windows installer, in English or Spanish depending on your system.
- Music folders are watched: songs you add, rename or delete show up in the library without scanning again.
- Open an audio file with Noxglow and it plays.
- Settings: app language and start with Windows.
- Plays ALAC (lossless `.m4a`).

## Fixed

- When a local song ends, the app moves on to the next one even with crossfade at 0. Repeat one repeats it, and Repeat all goes back to the start of the queue.
- Damaged files are skipped instead of stopping the queue.
- The edge light and the wallpaper no longer freeze.
- `.lrc` lyrics saved as ANSI or UTF-16 read correctly, and huge ones no longer choke the app.

## macOS and Linux

- Packages for macOS (`.dmg`, Apple Silicon) and Linux (`.deb`, `.rpm` and `.AppImage`). They are built in CI and have had less hands-on testing than Windows.
- The edge light listens through ScreenCaptureKit on macOS (it asks for Screen Recording permission) and through PipeWire or PulseAudio on Linux.

## Installing on Windows

- Download `Noxglow_x.y.z_x64-installer.exe`. `-setup.exe` is the same file and exists for the updater.
- It has no Authenticode signature, so SmartScreen may say "Windows protected your PC". Click "More info", then "Run anyway".
- If an older version does not find this update, install it by hand once.

## Known

- Recording the lyrics video needs ffmpeg installed; the app tells you if it is missing.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
