Noxglow 0.1.10: it updates itself, and Win+D leaves it alone.

## New

- Automatic updates. When you open Noxglow on Windows or from the Linux AppImage, it looks for a new version, installs it and restarts. If music is playing, it waits. You can turn it off in Settings, Extras. On macOS and with the other packages you still update by hand.

## Fixed

- Windows: pressing Win+D no longer hides the clock, the player and the lyrics. They stay on your desktop, where they belong.
- Windows: the first launch no longer opens a Windows Firewall alert. The phone remote only opens its port when you use it or cast to a TV. If you already had Noxglow, your phone link keeps working.

## Changed

- When the player is covered for 15 seconds, the YouTube video stops downloading until you can see it again. It can take a few seconds to come back; the cover shows meanwhile.
- Windows: the edge light no longer needs a browser page of its own. It is drawn directly on the graphics card.

## Installing on Windows

- Download `Noxglow_x.y.z_x64-installer.exe`. `-setup.exe` is the same file and exists for the updater.
- It has no Authenticode signature, so SmartScreen may say "Windows protected your PC". Click "More info", then "Run anyway".
- If an older version does not find this update, install it by hand once.

## macOS and Linux

- Packages for macOS (`.dmg`, Apple Silicon) and Linux (`.deb`, `.rpm` and `.AppImage`). They are built in CI and have had less hands-on testing than Windows.

## Known

- Recording the lyrics video needs ffmpeg installed; the app tells you if it is missing.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
