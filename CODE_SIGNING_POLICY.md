# Code signing policy

Noxglow is not currently a SignPath Foundation participant, so its Windows installers are not signed with Authenticode.

## What would get signed

If the project is accepted into [SignPath Foundation](https://signpath.org), only the Windows installers of Noxglow (`Noxglow_x.y.z_x64-setup.exe` and `Noxglow_x.y.z_x64_en-US.msi`) published on the [releases page](https://github.com/ShadowDark696/noxglow/releases) would be signed through [SignPath.io](https://about.signpath.io). They are built by the [`release.yml`](.github/workflows/release.yml) GitHub Actions workflow from a tagged commit of this repository. Nothing built outside that workflow would be signed, and every signing request would be approved by hand. The optional `Noxglow_x.y.z_x64-installer.exe` wrapper stays unsigned.

## Team roles

- Committers and reviewers: [ShadowDark696](https://github.com/ShadowDark696)
- Approvers: [ShadowDark696](https://github.com/ShadowDark696)

All members use multi-factor authentication on GitHub and SignPath.

## Privacy policy

Noxglow has no account, no telemetry and no analytics. This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

To show what is playing, Noxglow sends the title and artist of the current song to the services below. Nothing else about the user or the computer is sent.

| Purpose                               | Services                                                                                         |
| ------------------------------------- | ------------------------------------------------------------------------------------------------ |
| Synced lyrics                         | LRCLIB, Spicy Lyrics, Better Lyrics, NetEase, QQ Music, Kugou, Genius, Glowverse                 |
| Artwork, artist pages and music video | iTunes Search, TheAudioDB, YouTube, Apple Music                                                  |
| Playback sources the user connects    | Spotify, YouTube Music, SoundCloud                                                               |
| Optional features the user turns on   | Last.fm and ListenBrainz (scrobbling), Cloudflare quick tunnels (sharing the player with guests) |
| Downloads the user starts             | whisper.cpp engine and model (GitHub, Hugging Face) for automatic lyric sync, cloudflared        |
| Updates                               | GitHub Releases, only when the user presses "Check for updates"                                  |

Lyrics submitted to Glowverse are sent only when the user chooses to share them.

## Uninstalling

Windows: Settings > Apps > Installed apps > Noxglow > Uninstall.
