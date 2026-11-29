Primera versión pública de Noxglow: luz, letras y reproductor para tu escritorio que siguen la música que suena.

## Qué trae

- Letras sincronizadas palabra por palabra (y sílaba cuando el proveedor la tiene), coros debajo, duetos a los lados y puntos en las pausas. Más de 40 estilos: Liquid, Kinetic, Chrome, Typewriter, Neon, Fire y otros, más un modo Auto que elige uno según la canción.
- Letras de la comunidad: si una canción no tiene letra, podés compartir la tuya con Noxglow Lyrics.
- 12 diseños de reproductor con vidrio líquido real y aurora.
- Luz de borde con más de 30 estilos (Snake, Twin, Lava, Fireflies, Ripple, Fireworks, Equalizer y otros) que laten con la música.
- Fondo con el video musical oficial cuando existe, o un video tuyo.
- Fuentes: Spotify, Apple Music, YouTube Music, SoundCloud, Amazon Music y archivos locales. Selección automática de la que suena.
- Cola editable, playlists (también las de tu cuenta de YouTube Music), favoritos, temporizador para dormir, stickers, atajos globales y control remoto desde el teléfono.
- Grabar la letra en video, traducción de letras e integraciones con Discord, Last.fm y ListenBrainz.

## Instalar

- Windows: `Noxglow_x.y.z_x64-setup.exe` (o el `.msi`). El instalador no está firmado: SmartScreen puede avisar; "Más información" y "Ejecutar de todas formas".
- macOS: `.dmg`. Sin firma de Apple: clic derecho en la app y "Abrir" la primera vez.
- Linux: `.deb`, `.rpm` o `.AppImage`.
- Navegador (YouTube Music, Spotify Web, SoundCloud, Amazon Music): descomprimir `noxglow-bridge-*.zip`, abrir `chrome://extensions` (o `brave://extensions`), activar el modo desarrollador y "Cargar descomprimida".

## Conocido

- macOS y Linux compilan en CI pero tienen menos pruebas que Windows.
- Grabar el video de la letra necesita ffmpeg para que el MP4 abra en todos los reproductores (`winget install ffmpeg`); la app avisa si falta.
- Las actualizaciones automáticas funcionan a partir de la segunda versión.
