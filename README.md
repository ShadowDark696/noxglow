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
- **Sincroniza por voz** las letras que no tienen tiempos: escucha la cancion con whisper.cpp, y con "Mejor calidad" separa la voz con demucs (se instala solo, unos 4 GB).
- Temporizador para dormir, ecualizador visual, atajos globales, bandeja del sistema y traduccion de letras.

## Instalar

Bajar el instalador de la [ultima release](../../releases/latest):

| Sistema | Archivo                                                                                    |
| ------- | ------------------------------------------------------------------------------------------ |
| Windows | `Noxglow_x.y.z_x64-installer.exe` (recomendado)                                            |
| macOS   | `.dmg` (la primera vez: Ajustes del Sistema > Privacidad y seguridad > "Abrir igualmente") |
| Linux   | `.deb`, `.rpm` o `.AppImage`                                                               |

En Windows, `Noxglow_x.y.z_x64-installer.exe` y `Noxglow_x.y.z_x64-setup.exe` son el mismo instalador con la interfaz de Noxglow (luna y nebulosa), en espanol por defecto y con opcion de ingles. `Noxglow_x.y.z_x64-installer.exe` es la descarga recomendada; `Noxglow_x.y.z_x64-setup.exe` se mantiene publicado porque lo usa el actualizador y lleva su firma. El `.msi` es opcional y sobra para uso normal.

Ningun instalador de Windows tiene firma de Authenticode: SmartScreen puede avisar "Windows protegio tu PC"; entrar en "Mas informacion" y elegir "Ejecutar de todas formas". El actualizador valida las descargas con una firma propia (minisign), que no es firma de Authenticode.

Para reproductores web, descomprimir `noxglow-bridge-*.zip` y cargarlo en `chrome://extensions` con el modo desarrollador. Grabar video de la letra funciona mejor con [ffmpeg](https://ffmpeg.org) instalado (`winget install ffmpeg`).

En macOS la sincronizacion por voz usa whisper.cpp de Homebrew: `brew install whisper-cpp`.

## Desarrollo

Tauri 2 (Rust) + Svelte 5.

- Instalar: `pnpm install --frozen-lockfile`
- Desarrollo: `pnpm exec tauri dev`
- Solo frontend con datos de prueba: `pnpm exec vite`
- Instaladores: `pnpm exec tauri build` (salen en `src-tauri/target/release/bundle/`)

Para colaborar, leer [CONTRIBUTING.md](CONTRIBUTING.md).

## Code signing policy

Los instaladores de Windows salen sin firma de Authenticode. El flujo queda preparado para firmar con [SignPath.io](https://about.signpath.io) y [SignPath Foundation](https://signpath.org) si la solicitud se aprueba. Roles, que se firmaria, opciones para firmar mas adelante y politica de privacidad en [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).

## Licencia

[MIT](LICENSE). Las portadas y el arte que se ven en las capturas pertenecen a sus autores.
