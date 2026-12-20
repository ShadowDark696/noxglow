Noxglow 0.1.2: arreglos de reproducción local, cola, video de letras y avisos de error.

## Arreglos

- La reproducción local vuelve a funcionar en MP3, FLAC, OGG, M4A/AAC y WAV; los decodificadores de audio faltaban en el instalador de 0.1.1.
- Previous vuelve a la pista anterior real y Next ya no queda atascado repitiendo la misma canción.
- El video de letras con un tema local graba el audio que suena en la PC, no solo el del navegador; el MP4 ya no sale mudo.
- Si un archivo local borrado no se puede reproducir, la app muestra un aviso visible y limpia el título anterior.

## Instalar

- Windows: `Noxglow_x.y.z_x64-setup.exe` es la descarga principal (o el `.msi`). También se publica `Noxglow_x.y.z_x64-installer.exe`, el instalador con la interfaz de Noxglow, como extra opcional. El instalador pesa unos 20-23 MB y el programa instalado ocupa unos 34 MB. Ninguno de los instaladores tiene firma de Authenticode, así que SmartScreen puede avisar: "Más información" y "Ejecutar de todas formas".
- macOS: `.dmg`. La app tiene firma ad-hoc, sin notarizar por Apple. La primera vez macOS la bloquea: abrir Ajustes del Sistema > Privacidad y seguridad y tocar "Abrir igualmente". También sirve `xattr -dr com.apple.quarantine /Applications/Noxglow.app` en Terminal.
- Linux: `.deb`, `.rpm` o `.AppImage`.
- Navegador (YouTube Music, Spotify Web, SoundCloud, Amazon Music): descomprimir `noxglow-bridge-*.zip`, abrir `chrome://extensions` (o `brave://extensions`), activar el modo desarrollador y "Cargar descomprimida".

## Conocido

- macOS y Linux compilan en CI pero tienen menos pruebas que Windows. La captura de audio para la luz de borde usa PipeWire o PulseAudio en Linux y ScreenCaptureKit en macOS; en macOS hay que conceder Grabación de pantalla en Ajustes del Sistema > Privacidad y seguridad.
- Grabar el video de la letra necesita ffmpeg instalado; la app avisa si falta.
- Quien tenga 0.1.0 o 0.1.1 recibe la actualización por el actualizador firmado desde Ajustes > Extras.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
