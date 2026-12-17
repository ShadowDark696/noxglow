<p align="center">
  <img src=".github/assets/hero.webp" alt="Noxglow sonando en el escritorio" width="900">
</p>

<h1 align="center">Noxglow</h1>

<p align="center">
  Luz, letras y reproductor para tu escritorio que siguen la musica que suena.<br>
  Windows, macOS y Linux. Gratis y de codigo abierto.
</p>

## Que es

Noxglow convierte el escritorio en un escenario para la cancion que estas escuchando, venga de donde venga: Spotify, Apple Music, YouTube Music, SoundCloud, Amazon Music o tus archivos. Detecta lo que suena y arma alrededor la portada, las letras sincronizadas, la luz y el fondo.

## Lo que trae

- **Letras sincronizadas** palabra por palabra, con coros, duetos y mas de 40 estilos (Liquid, Kinetic, Chrome, Neon, Fire...).
- **Glowverse**: letras de la comunidad. Si una cancion no esta sincronizada, la sincronizas y la compartis; se publica despues de revision.
- **12 disenos de reproductor** con vidrio liquido real, aurora y luz de borde que laten con la musica.
- **Fondo con el videoclip oficial** cuando existe, y otro clip del mismo artista con un clic.
- **Cola, playlists y favoritos**, incluidas las playlists de tu cuenta de YouTube Music.
- **Graba la letra en video** para compartirla.
- Temporizador para dormir, ecualizador visual, atajos globales, bandeja del sistema y traduccion de letras.

## Instalar

Bajar el instalador de la [ultima release](../../releases/latest):

| Sistema | Archivo                                                                                    |
| ------- | ------------------------------------------------------------------------------------------ |
| Windows | `Noxglow_x.y.z_x64-setup.exe` o `.msi`                                                     |
| macOS   | `.dmg` (la primera vez: Ajustes del Sistema > Privacidad y seguridad > "Abrir igualmente") |
| Linux   | `.deb`, `.rpm` o `.AppImage`                                                               |

Para reproductores web, descomprimir `noxglow-bridge-*.zip` y cargarlo en `chrome://extensions` con el modo desarrollador. Grabar video de la letra funciona mejor con [ffmpeg](https://ffmpeg.org) instalado (`winget install ffmpeg`).

## Desarrollo

Tauri 2 (Rust) + Svelte 5.

- Instalar: `pnpm install --frozen-lockfile`
- Desarrollo: `pnpm exec tauri dev`
- Solo frontend con datos de prueba: `pnpm exec vite`
- Instaladores: `pnpm exec tauri build` (salen en `src-tauri/target/release/bundle/`)

### Publicar una version

1. Subir la version en `package.json`, `src-tauri/tauri.conf.json` y `src-tauri/Cargo.toml` (las tres tienen que coincidir con el tag) y actualizar `.github/release-notes.md`.
2. Tener el repo publico y los secrets `TAURI_SIGNING_PRIVATE_KEY` y `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` cargados en Actions.
3. `git tag vX.Y.Z` y `git push origin vX.Y.Z`.
4. `release.yml` arma los instaladores firmados de los 3 sistemas, el zip de la extension y `latest.json` para el actualizador, y publica la release con sus notas.

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org). Roles, qué se firma y política de privacidad en [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).

## Licencia

[MIT](LICENSE). Las portadas y el arte que se ven en las capturas pertenecen a sus autores.
