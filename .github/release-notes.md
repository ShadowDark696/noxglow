Noxglow 0.1.1: la app habla tu idioma en todos lados y la sincronización de letras mejora en Linux y macOS.

## Novedades

- Toda la interfaz sigue el idioma elegido: botones del reproductor, ajustes, filtros de búsqueda, integraciones, reloj, "a continuación" y aleatorio.
- Sincronizar letras: botón "mejor calidad" que instala Python, Demucs y faster-whisper con uv; motor Whisper nativo en Linux y whisper-cli de Homebrew en macOS.
- Si un navegador reproduce música y Noxglow no la ve, la app sugiere instalar la extensión. El aviso se puede apagar para siempre.

## Arreglos

- Una pestaña del navegador ya no cuenta como dos reproductores, "a continuación" sigue la radio de YouTube Music y la letra se muestra mientras carga.
- Los videos 4:3 de fondo se reproducen en lugar de tomarse como portada fija, y los estados tardíos del navegador ya no rebobinan la letra.
- El panel del reproductor se abre arriba de la barra cuando no entra abajo.
- Dependencias del instalador actualizadas.

## Instalar

- Windows: `Noxglow_x.y.z_x64-setup.exe` (o el `.msi`). El instalador pesa unos 20 MB y el programa instalado ocupa unos 34 MB. El instalador no tiene firma de Authenticode, así que SmartScreen puede avisar: "Más información" y "Ejecutar de todas formas".
- macOS: `.dmg`. La app tiene firma ad-hoc, sin notarizar por Apple. La primera vez macOS la bloquea: abrir Ajustes del Sistema > Privacidad y seguridad y tocar "Abrir igualmente". También sirve `xattr -dr com.apple.quarantine /Applications/Noxglow.app` en Terminal.
- Linux: `.deb`, `.rpm` o `.AppImage`.
- Navegador (YouTube Music, Spotify Web, SoundCloud, Amazon Music): descomprimir `noxglow-bridge-*.zip`, abrir `chrome://extensions` (o `brave://extensions`), activar el modo desarrollador y "Cargar descomprimida".

## Conocido

- macOS y Linux compilan en CI pero tienen menos pruebas que Windows. La captura de audio para la luz de borde usa PipeWire o PulseAudio en Linux y ScreenCaptureKit en macOS; en macOS hay que conceder Grabación de pantalla en Ajustes del Sistema > Privacidad y seguridad.
- Grabar el video de la letra necesita ffmpeg instalado; la app avisa si falta.
- Es la primera actualización que llega por el actualizador firmado: quien tenga la 0.1.0 la recibe sola desde Ajustes > Extras.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
