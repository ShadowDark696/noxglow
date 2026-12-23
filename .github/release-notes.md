Noxglow 0.1.12: connecting your browser now comes with pictures.

## New

- Connecting the browser extension is a step by step guide with real screenshots and arrows, made for Chrome, Edge and Brave. It copies what you need to paste at each step.
- Noxglow lets Wallpaper Engine go first: while it is open you see its wallpaper, and Noxglow's comes back when it closes. You can turn this off in Settings > Wallpaper.

## Fixed

- The guide said it had opened your browser's extensions page, but you got a blank tab.
- The player should no longer hide when you press Win+D, and the edge light should come back with it.

## Installing on Windows

- Download `Noxglow_x.y.z_x64-installer.exe`. `-setup.exe` is the same file and exists for the updater.
- It has no Authenticode signature, so SmartScreen may say "Windows protected your PC". Click "More info", then "Run anyway".
- If an older version does not find this update, install it by hand once.

## macOS and Linux

- Packages for macOS (`.dmg`, Apple Silicon) and Linux (`.deb`, `.rpm` and `.AppImage`). They are built in CI and have had less hands-on testing than Windows.

## Known

- Recording the lyrics video needs ffmpeg installed; the app tells you if it is missing.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
