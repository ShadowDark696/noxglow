<p align="center">
  <img src=".github/assets/hero.webp" alt="Noxglow sonando en el escritorio" width="900">
</p>

<h1 align="center">Noxglow</h1>

<p align="center">
  Luz, letras y reproductor para tu escritorio que siguen la música que suena.<br>
  Windows, macOS y Linux. Gratis y de código abierto.
</p>

<p align="center">
  <a href="https://shadowdark696.github.io/noxglow/"><b>Página</b></a> · <a href="../../releases/latest"><b>Descargar</b></a> · <a href="README.md">English</a>
</p>

## Qué es

Noxglow convierte el escritorio en un escenario para la canción que estás escuchando, venga de donde venga: Spotify, Apple Music, YouTube Music, SoundCloud, Amazon Music o tus archivos. Detecta lo que suena y arma alrededor la portada, las letras sincronizadas, la luz y el fondo.

## Lo que trae

- **Letras sincronizadas** palabra por palabra, con coros, duetos y más de 40 estilos (Liquid, Kinetic, Chrome, Neon, Fire...).
- **Glowverse**: letras de la comunidad. Si una canción no está sincronizada, la sincronizas y la compartes; se publica después de revisión.
- **12 diseños de reproductor** con vidrio líquido real, aurora y luz de borde que laten con la música.
- **Fondo con el videoclip oficial** cuando existe, y otro clip del mismo artista con un clic.
- **Tus archivos**: agrega carpetas y la biblioteca se actualiza sola cuando cambian.
- **Cola, playlists y favoritos**, incluidas las playlists de tu cuenta de YouTube Music.
- **Graba la letra en video** para compartirla.
- **Sincroniza por voz** las letras que no tienen tiempos: escucha la canción con whisper.cpp, y con "Mejor calidad" separa la voz con demucs (se instala solo, unos 4 GB).
- Temporizador para dormir, ecualizador visual, atajos globales, bandeja del sistema y traducción de letras.

## Instalar

Descarga el instalador de la [última release](../../releases/latest):

| Sistema | Archivo                                                                                    |
| ------- | ------------------------------------------------------------------------------------------ |
| Windows | `Noxglow_x.y.z_x64-installer.exe` (recomendado)                                            |
| macOS   | `.dmg` (la primera vez: Ajustes del Sistema > Privacidad y seguridad > "Abrir igualmente") |
| Linux   | `.deb`, `.rpm` o `.AppImage`                                                               |

En Windows, `Noxglow_x.y.z_x64-installer.exe` y `Noxglow_x.y.z_x64-setup.exe` son el mismo instalador, en español o inglés según el idioma del sistema. El primero es la descarga recomendada; el segundo se publica porque lo usa el actualizador y lleva su firma. El `.msi` es opcional y sobra para uso normal.

Ningún instalador de Windows tiene firma de Authenticode: SmartScreen puede avisar "Windows protegió tu PC"; entra en "Más información" y elige "Ejecutar de todas formas". El actualizador valida las descargas con una firma propia (minisign), que no es firma de Authenticode.

Las apps de escritorio, como Spotify, funcionan sin configurar nada. Para música en el navegador, abre Ajustes > Extras > Extensión del navegador: la extensión viene con la app y Noxglow te guía para cargarla en Chrome, Edge o Brave. El `noxglow-bridge-*.zip` de la release es la misma extensión suelta. Grabar video de la letra necesita [ffmpeg](https://ffmpeg.org) (`winget install ffmpeg`).

En macOS la sincronización por voz usa whisper.cpp de Homebrew: `brew install whisper-cpp`.

## Desarrollo

Tauri 2 (Rust) + Svelte 5.

- Instalar: `pnpm install --frozen-lockfile`
- Desarrollo: `pnpm exec tauri dev`
- Solo la interfaz con datos de prueba: `pnpm exec vite`
- Instaladores: `pnpm exec tauri build` (salen en `src-tauri/target/release/bundle/`)

Para colaborar, lee [CONTRIBUTING.es.md](CONTRIBUTING.es.md).

## Code signing policy

Los instaladores de Windows salen sin firma de Authenticode. El flujo queda preparado para firmar con [SignPath.io](https://about.signpath.io) y [SignPath Foundation](https://signpath.org) si la solicitud se aprueba. Roles, qué se firmaría, opciones para más adelante y política de privacidad en [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).

## Licencia

[MIT](LICENSE). Las portadas y el arte que se ven en las capturas pertenecen a sus autores. `src-tauri/nsis/installer.nsi` parte de la plantilla de [Tauri](https://github.com/tauri-apps/tauri) (MIT / Apache-2.0).
