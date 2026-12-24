Noxglow 0.1.16: the player designs, tried with real songs this time.

## Fixed

- The Showcase design was empty with most real songs. It is back, and it stays below the clock.
- Studio, Dial, Spotlight and Vision show covers from your queue when there are no albums to show.
- Long song titles and artist names no longer push the covers around.
- With the player at its largest size, the clock shrinks to fit instead of being cut off at the top.
- The "Lyrics only" button was half off the screen in seven designs.

## Installing on Windows

- Download `Noxglow_x.y.z_x64-installer.exe`. `-setup.exe` is the same file and exists for the updater.
- It has no Authenticode signature, so SmartScreen may say "Windows protected your PC". Click "More info", then "Run anyway".
- If an older version does not find this update, install it by hand once.

## macOS and Linux

- Packages for macOS (`.dmg`, Apple Silicon) and Linux (`.deb`, `.rpm` and `.AppImage`). They are built in CI and have had less hands-on testing than Windows.

## Known

- Recording the lyrics video needs ffmpeg installed; the app tells you if it is missing.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
