Primera versión pública de Noxglow: luz, letras y reproductor para tu escritorio que siguen la música que suena.

## Qué trae

- Letras sincronizadas palabra por palabra (y sílaba cuando el proveedor la tiene), coros debajo, duetos a los lados y puntos en las pausas. Más de 40 estilos: Liquid, Kinetic, Chrome, Typewriter, Neon, Fire y otros.
- Glowverse: letras de la comunidad. Si una canción no está sincronizada, la sincronizás y la compartís; se publica después de revisión.
- Graba la letra en video para compartirla (necesita ffmpeg instalado; la app avisa si falta).
- 12 diseños de reproductor con vidrio líquido real, aurora y luz de borde que laten con la música.
- Fondo con el video musical oficial cuando existe.
- Fuentes: Spotify, Apple Music, YouTube Music, SoundCloud, Amazon Music y archivos locales. Selección automática de la que suena.
- Cola, playlists y favoritos, listas inteligentes que se actualizan solas, temporizador para dormir y bandeja del sistema.
- Ecualizador de diez bandas con frecuencias movibles, normalizador de nivel y limitador que evita el clipeo, todo en una pantalla.
- Biblioteca local pensada para decenas de miles de pistas: el segundo indexado solo mira lo que cambió, la app sigue altas, bajas y renombres en vivo y la búsqueda encuentra por fragmentos y sin importar acentos.
- Letras locales: un `.lrc` junto a la canción tiene prioridad y se vuelve a leer si cambia.
- Ahorro de memoria y calidad visual ajustables (Ajustes > Rendimiento): con la música en pausa la app cierra lo que no se ve.
- Fundido entre canciones locales (Ajustes > Rendimiento) y nivel parejo por pista en archivos propios: cada canción se mide una vez y se ajusta al nivel común.
- Actualizaciones firmadas automáticas: Noxglow avisa cuando hay una versión nueva y la descarga e instala desde GitHub Releases (Ajustes > Extras). Sin cuenta y sin servidor propio.

## Instalar

- Windows: `Noxglow_x.y.z_x64-setup.exe` (o el `.msi`). El instalador pesa unos 20 MB y el programa instalado ocupa unos 34 MB. El instalador no tiene firma de Authenticode, así que SmartScreen puede avisar: "Más información" y "Ejecutar de todas formas".
- macOS: `.dmg`. La app tiene firma ad-hoc, sin notarizar por Apple. La primera vez macOS la bloquea: abrir Ajustes del Sistema > Privacidad y seguridad y tocar "Abrir igualmente". También sirve `xattr -dr com.apple.quarantine /Applications/Noxglow.app` en Terminal.
- Linux: `.deb`, `.rpm` o `.AppImage`.
- Navegador (YouTube Music, Spotify Web, SoundCloud, Amazon Music): descomprimir `noxglow-bridge-*.zip`, abrir `chrome://extensions` (o `brave://extensions`), activar el modo desarrollador y "Cargar descomprimida".

## Conocido

- macOS y Linux compilan en CI pero tienen menos pruebas que Windows. La captura de audio para la luz de borde usa PipeWire o PulseAudio en Linux y ScreenCaptureKit en macOS; en macOS hay que conceder Grabación de pantalla en Ajustes del Sistema > Privacidad y seguridad.
- Grabar el video de la letra necesita ffmpeg instalado; la app avisa si falta.
- Esta es la primera release que ejercita el actualizador firmado de punta a punta.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
