# Code signing policy

## Current status

Noxglow is not currently a SignPath Foundation participant, so its Windows installers are not signed with Authenticode. Both published installers (`Noxglow_x.y.z_x64-installer.exe` and `Noxglow_x.y.z_x64-setup.exe`, which share the same Noxglow installer UI) and the `.msi` report `NotSigned`. SmartScreen can warn "Windows protected your PC"; choose "More info" and "Run anyway". The updater checks a separate minisign signature; that signature only authenticates updates and is not an Authenticode signature.

## What would get signed

If the project is accepted into [SignPath Foundation](https://signpath.org), the Windows installers of Noxglow built by the [`release.yml`](.github/workflows/release.yml) GitHub Actions workflow from a tagged commit of this repository would be signed through [SignPath.io](https://about.signpath.io). Nothing built outside that workflow would be signed, and every signing request would be approved by hand. Today that configuration covers `Noxglow_x.y.z_x64-setup.exe` and `Noxglow_x.y.z_x64_en-US.msi`. The recommended `Noxglow_x.y.z_x64-installer.exe` download is a copy of the same installer; it stays unsigned unless the SignPath artifact configuration and workflow are extended to sign it too.

## Options to sign later

1. **SignPath Foundation (free for open source):** the application sent on 2026-12-17 was declined because the project had little public visibility. The project can apply again later with more stars, downloads or public activity. Approval is manual and each signing request is reviewed.
2. **Paid SignPath or another hosted signing service:** removes the open-source visibility requirement but has a recurring cost. The workflow already has a conditional SignPath step that can be enabled with credentials.
3. **Code-signing certificate from a certificate authority:** an open-source or commercial OV certificate (for example Certum Open Source) or an EV certificate, used with `signtool` or `jsign`. It requires identity validation and a hardware token or cloud HSM. SmartScreen reputation is built over time; a new OV certificate can still show warnings at first.
4. **Azure Artifact Signing (formerly Trusted Signing):** a Microsoft-managed signing service with a monthly fee. Individual accounts are only available in some countries (the United States and Canada at the time of writing), and organizations need an account history.
5. **Microsoft Store (MSIX):** the Store signs packages it distributes, so Store installations do not show the SmartScreen warning for an unknown publisher. Sideloaded MSIX packages still need a trusted certificate. The repository has a Store workflow and MSIX files prepared, but no Store account is set up yet.

None of these options is active today. Any future signing should cover both Windows installers users are told to download, not only one of them.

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
