Noxglow 0.1.3: los dos instaladores de Windows usan la interfaz de Noxglow.

## Instaladores

- `Noxglow_x.y.z_x64-installer.exe` y `Noxglow_x.y.z_x64-setup.exe` son el mismo instalador con la interfaz de luna y nebulosa de Noxglow, en vez del asistente genérico de NSIS. Arranca en español por defecto y permite cambiar a inglés con el selector ES/EN.
- `Noxglow_x.y.z_x64-installer.exe` es la descarga recomendada. `Noxglow_x.y.z_x64-setup.exe` es el mismo archivo: se mantiene publicado porque lo usa el actualizador, que necesita su firma propia (minisign). El `.msi` es opcional y sobra para uso normal.
- Ningún instalador de Windows tiene firma de Authenticode: SmartScreen puede avisar "Windows protegió tu PC"; entrar en "Más información" y elegir "Ejecutar de todas formas". La firma minisign del actualizador no es firma de Authenticode.
- Incluye los arreglos de 0.1.2: reproducción local en MP3, FLAC, OGG, M4A/AAC y WAV, Previous/Next, video de letras con audio y aviso visible cuando un archivo local no se puede reproducir.
- Quien tenga 0.1.0, 0.1.1 o 0.1.2 recibe la actualización por el actualizador (firma minisign de Tauri) desde Ajustes > Extras. El instalador pesa unos 23 MB y el programa instalado ocupa unos 34 MB.

## macOS, Linux y navegador

- macOS: `.dmg`. La app tiene firma ad-hoc, sin notarizar por Apple. La primera vez macOS la bloquea: abrir Ajustes del Sistema > Privacidad y seguridad y tocar "Abrir igualmente". También sirve `xattr -dr com.apple.quarantine /Applications/Noxglow.app` en Terminal.
- Linux: `.deb`, `.rpm` o `.AppImage`.
- Navegador (YouTube Music, Spotify Web, SoundCloud, Amazon Music): descomprimir `noxglow-bridge-*.zip`, abrir `chrome://extensions` (o `brave://extensions`), activar el modo desarrollador y "Cargar descomprimida".

## Conocido

- macOS y Linux compilan en CI pero tienen menos pruebas que Windows. La captura de audio para la luz de borde usa PipeWire o PulseAudio en Linux y ScreenCaptureKit en macOS; en macOS hay que conceder Grabación de pantalla en Ajustes del Sistema > Privacidad y seguridad.
- Grabar el video de la letra necesita ffmpeg instalado; la app avisa si falta.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
