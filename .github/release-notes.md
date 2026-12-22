Noxglow 0.1.6: auto-avance con fundido en 0 y paquetes de macOS y Linux.

## Arreglos

- Con Fundido en 0, al terminar una pista local la app pasa sola a la siguiente de la cola en vez de detenerse. Con Repetir una repite la misma pista y con Repetir todo da la vuelta a la cola.

## macOS y Linux

- Esta version publica paquetes de macOS (`Noxglow_x.y.z_aarch64.dmg` y `Noxglow.app.tar.gz` con su `.sig`) y de Linux (`Noxglow_x.y.z_amd64.deb`, `Noxglow-x.y.z-1.x86_64.rpm` y `Noxglow_x.y.z_amd64.AppImage` con su `.sig`), ademas de los instaladores de Windows.
- `latest.json` incluye ahora `windows-x86_64`, `darwin-aarch64` y `linux-x86_64` para el actualizador.

## Instaladores

- `Noxglow_x.y.z_x64-installer.exe` y `Noxglow_x.y.z_x64-setup.exe` son el mismo instalador con la interfaz de Noxglow. `-installer.exe` es la descarga recomendada; `-setup.exe` es el mismo archivo porque lo usa el actualizador, que necesita su firma propia (minisign).
- Ningun instalador de Windows tiene firma de Authenticode: SmartScreen puede avisar "Windows protegio tu PC"; entrar en "Mas informacion" y elegir "Ejecutar de todas formas". La firma minisign del actualizador no es firma de Authenticode.
- Quien tenga 0.1.0, 0.1.1, 0.1.2, 0.1.3 o 0.1.4 en Windows puede instalar esta version a mano; desde 0.1.5 el actualizador de Ajustes > Extras funciona con el token de GitHub configurado en `%APPDATA%\app.noxglow.desktop\updater.json` o en `NOXGLOW_UPDATE_TOKEN`.

## Conocido

- Los paquetes de macOS y Linux se generan en CI; tienen menos pruebas manuales que Windows. La captura de audio para la luz de borde usa PipeWire o PulseAudio en Linux y ScreenCaptureKit en macOS; en macOS hay que conceder Grabacion de pantalla en Ajustes del Sistema > Privacidad y seguridad.
- Grabar el video de la letra necesita ffmpeg instalado; la app avisa si falta.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
