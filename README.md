<p align="center">
  <img src=".github/assets/hero.webp" alt="Noxglow playing on the desktop" width="900">
</p>

<h1 align="center">Noxglow</h1>

<p align="center">
  Light, lyrics and a player for your desktop that follow whatever is playing.<br>
  Windows, macOS and Linux. Free and open source.
</p>

<p align="center">
  <a href="https://shadowdark696.github.io/noxglow/"><b>Website</b></a> · <a href="../../releases/latest"><b>Download</b></a> · <a href="README.es.md">Español</a>
</p>

## What it is

Noxglow turns your desktop into a stage for the song you are listening to, wherever it comes from: Spotify, Apple Music, YouTube Music, SoundCloud, Amazon Music or your own files. It picks up what is playing and builds the artwork, the synced lyrics, the light and the background around it.

## What you get

- **Synced lyrics**, word by word, with choruses, duets and more than 40 looks (Liquid, Kinetic, Chrome, Neon, Fire...).
- **Glowverse**: community lyrics. If a song is not synced, sync it and share it; it goes live after review.
- **12 player designs** in real liquid glass, with an aurora and an edge light that beat with the music.
- **The official music video as your wallpaper** when there is one, and another clip from the same artist in one click.
- **Your files**: add folders and the library updates itself when they change.
- **Queue, playlists and favorites**, including the playlists in your YouTube Music account.
- **Record the lyrics as a video** and share it.
- **Sync by voice** for lyrics with no timing: it listens to the song with whisper.cpp, and "Best quality" separates the vocals with demucs (installs itself, about 4 GB).
- Sleep timer, visual equalizer, global shortcuts, system tray and lyrics translation.

## Install

Get the installer from the [latest release](../../releases/latest):

| System  | File                                                                      |
| ------- | ------------------------------------------------------------------------- |
| Windows | `Noxglow_x.y.z_x64-installer.exe` (recommended)                           |
| macOS   | `.dmg` (first time: System Settings > Privacy & Security > "Open Anyway") |
| Linux   | `.deb`, `.rpm` or `.AppImage`                                             |

On Windows, `Noxglow_x.y.z_x64-installer.exe` and `Noxglow_x.y.z_x64-setup.exe` are the same installer, in English or Spanish depending on your system. The first one is the recommended download; the second one is published because the updater uses it and it carries its signature. The `.msi` is optional.

No Windows installer has an Authenticode signature, so SmartScreen may say "Windows protected your PC". Click "More info", then "Run anyway". The updater checks downloads with its own signature (minisign), which is not Authenticode.

Desktop apps such as Spotify work without setup. For music in the browser, open Settings > Extras > Browser extension: the extension comes with the app and Noxglow walks you through loading it in Chrome, Edge or Brave. `noxglow-bridge-*.zip` in the release is the same extension on its own. Recording the lyrics video needs [ffmpeg](https://ffmpeg.org) (`winget install ffmpeg`).

On macOS, sync by voice uses whisper.cpp from Homebrew: `brew install whisper-cpp`.

## Development

Tauri 2 (Rust) + Svelte 5.

- Install: `pnpm install --frozen-lockfile`
- Develop: `pnpm exec tauri dev`
- Interface only, with sample data: `pnpm exec vite`
- Installers: `pnpm exec tauri build` (they land in `src-tauri/target/release/bundle/`)

To contribute, read [CONTRIBUTING.md](CONTRIBUTING.md).

## Code signing policy

The Windows installers ship without an Authenticode signature. The workflow is ready to sign with [SignPath.io](https://about.signpath.io) and [SignPath Foundation](https://signpath.org) if the application is approved. Roles, what would be signed, later options and the privacy policy are in [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).

## License

[MIT](LICENSE). The covers and artwork shown in the screenshots belong to their authors. `src-tauri/nsis/installer.nsi` starts from the [Tauri](https://github.com/tauri-apps/tauri) template (MIT / Apache-2.0).
