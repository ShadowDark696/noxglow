Noxglow 0.1.5: arreglo del actualizador con el repositorio privado.

## Arreglos

- El actualizador vuelve a funcionar con el repositorio privado: con un token de GitHub en `updater.json` (`%APPDATA%\app.noxglow.desktop\updater.json`) o en `NOXGLOW_UPDATE_TOKEN`, la app consulta la última release por la API de GitHub, descarga el instalador y su firma, y la verifica antes de instalar.
- Sin token, el actualizador sigue usando el manifiesto público `latest.json` cuando el repositorio vuelva a ser público.
- Se mantiene el instalador con la interfaz de luna y nebulosa de Noxglow, en español por defecto y con selector ES/EN.

## Instaladores

- `Noxglow_x.y.z_x64-installer.exe` y `Noxglow_x.y.z_x64-setup.exe` son el mismo instalador con la interfaz de Noxglow. `-installer.exe` es la descarga recomendada; `-setup.exe` es el mismo archivo porque lo usa el actualizador, que necesita su firma propia (minisign).
- Ningún instalador de Windows tiene firma de Authenticode: SmartScreen puede avisar "Windows protegió tu PC"; entrar en "Más información" y elegir "Ejecutar de todas formas". La firma minisign del actualizador no es firma de Authenticode.
- Quien tenga 0.1.0, 0.1.1, 0.1.2, 0.1.3 o 0.1.4 en Windows puede instalar esta versión a mano; desde 0.1.5 el actualizador de Ajustes > Extras funciona con el token configurado.

## macOS y Linux

- Esta versión publica solo los instaladores de Windows porque el repositorio es privado y el CI no genera los paquetes de macOS ni Linux.

## Conocido

- macOS y Linux compilan en CI público pero tienen menos pruebas que Windows. La captura de audio para la luz de borde usa PipeWire o PulseAudio en Linux y ScreenCaptureKit en macOS; en macOS hay que conceder Grabación de pantalla en Ajustes del Sistema > Privacidad y seguridad.
- Grabar el video de la letra necesita ffmpeg instalado; la app avisa si falta.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
