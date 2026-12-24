Noxglow 0.2.0: tested the way people actually use it.

The number jumps because 0.1.16 looks older than 0.1.7. It never was.

## Fixed

- YouTube ads no longer show up as the song that is playing.
- Changing your mind quickly between a song on your PC and one in the browser no longer leaves both playing.
- Guests at a party can find songs while a song from your PC is playing.
- The Tile and Pocket designs were cut off in the corner of the screen.
- Long titles in the Spotlight design no longer run into the clock on small screens.
- Settings no longer stack some texts one word per line.

If you use the browser extension, restart your browser after updating, or press the reload arrow on the extension. Two of these fixes live there.

## Installing on Windows

- Download `Noxglow_x.y.z_x64-installer.exe`. `-setup.exe` is the same file and exists for the updater.
- It has no Authenticode signature, so SmartScreen may say "Windows protected your PC". Click "More info", then "Run anyway".
- If an older version does not find this update, install it by hand once.

## macOS and Linux

- Packages for macOS (`.dmg`, Apple Silicon) and Linux (`.deb`, `.rpm` and `.AppImage`). They are built in CI and have had less hands-on testing than Windows.

## Known

- Recording the lyrics video needs ffmpeg installed; the app tells you if it is missing.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
