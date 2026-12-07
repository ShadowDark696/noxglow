Primera version publica de Noxglow: luz, letras y reproductor para tu escritorio que siguen la musica que suena.

## Que trae

- Letras sincronizadas palabra por palabra (y silaba cuando el proveedor la tiene), coros debajo, duetos a los lados y puntos en las pausas. Mas de 40 estilos: Liquid, Kinetic, Chrome, Typewriter, Neon, Fire y otros.
- 12 disenos de reproductor con vidrio liquido real, aurora y luz de borde que laten con la musica.
- Fondo con el video musical oficial cuando existe.
- Fuentes: Spotify, Apple Music, YouTube Music, SoundCloud, Amazon Music y archivos locales. Seleccion automatica de la que suena.
- Cola, playlists y favoritos, temporizador para dormir, ecualizador visual, bandeja del sistema.
- Fundido entre canciones locales (Ajustes > Rendimiento) y nivel parejo por pista en archivos propios: cada cancion se mide una vez y se ajusta al nivel comun.
- Actualizaciones firmadas automaticas: Noxglow avisa cuando hay una version nueva y la descarga e instala desde GitHub Releases (Ajustes > Extras). Sin cuenta y sin servidor propio.

## Instalar

- Windows: `Noxglow_x.y.z_x64-setup.exe` (o el `.msi`). El instalador pesa unos 20 MB, por encima del objetivo original de 15 MB; el programa instalado ocupa unos 34 MB. El instalador no esta firmado: SmartScreen puede avisar; "Mas informacion" y "Ejecutar de todas formas".
- macOS: `.dmg`. Sin firma de Apple: clic derecho en la app y "Abrir" la primera vez.
- Linux: `.deb`, `.rpm` o `.AppImage`.
- Navegador (YouTube Music, Spotify Web, SoundCloud, Amazon Music): descomprimir `noxglow-bridge-*.zip`, abrir `chrome://extensions` (o `brave://extensions`), activar el modo desarrollador y "Cargar descomprimida".

## Conocido

- macOS y Linux compilan en CI pero tienen menos pruebas que Windows. En esos sistemas la luz de borde todavia no late con la musica: la captura del audio del sistema solo existe en Windows.
- Grabar el video de la letra necesita ffmpeg instalado; la app avisa si falta.
- El actualizador firmado necesita esta release publicada y las claves de firma en CI; esta es la primera release que lo ejercita de punta a punta.
