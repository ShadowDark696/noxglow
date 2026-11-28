Primera version publica de Noxglow: luz, letras y reproductor para tu escritorio que siguen la musica que suena.

## Que trae

- Letras sincronizadas palabra por palabra (y silaba cuando el proveedor la tiene), coros debajo, duetos a los lados y puntos en las pausas. Mas de 40 estilos: Liquid, Kinetic, Chrome, Typewriter, Neon, Fire y otros.
- 12 disenos de reproductor con vidrio liquido real, aurora y luz de borde que laten con la musica.
- Fondo con el video musical oficial cuando existe.
- Fuentes: Spotify, Apple Music, YouTube Music, SoundCloud, Amazon Music y archivos locales. Seleccion automatica de la que suena.
- Cola, playlists y favoritos, temporizador para dormir, ecualizador visual, bandeja del sistema.

## Instalar

- Windows: `Noxglow_x.y.z_x64-setup.exe` (o el `.msi`). El instalador no esta firmado: SmartScreen puede avisar; "Mas informacion" y "Ejecutar de todas formas".
- macOS: `.dmg`. Sin firma de Apple: clic derecho en la app y "Abrir" la primera vez.
- Linux: `.deb`, `.rpm` o `.AppImage`.
- Navegador (YouTube Music, Spotify Web, SoundCloud, Amazon Music): descomprimir `noxglow-bridge-*.zip`, abrir `chrome://extensions` (o `brave://extensions`), activar el modo desarrollador y "Cargar descomprimida".

## Conocido

- macOS y Linux compilan en CI pero tienen menos pruebas que Windows.
- Grabar el video de la letra necesita ffmpeg para que el MP4 abra en todos los reproductores (`winget install ffmpeg`); la app avisa si falta.
- Las actualizaciones automaticas funcionan a partir de la segunda version.
