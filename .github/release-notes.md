Noxglow 0.1.4: arreglo de la cola restaurada y letras locales verificadas.

## Arreglos

- Al reiniciar la app con una pista en la cola y reproducirla, la interfaz ya no queda en "Nothing playing": muestra la pista actual, avanza la posición y la cola no duplica la canción.
- Las letras locales se cargan y avanzan: archivo `.lrc` junto al audio o en la subcarpeta `lyrics/`. Una pista sin letra sigue mostrando "No lyrics for this song".
- Se mantiene el instalador con la interfaz de luna y nebulosa de Noxglow, en español por defecto y con selector ES/EN.

## Instaladores

- `Noxglow_x.y.z_x64-installer.exe` y `Noxglow_x.y.z_x64-setup.exe` son el mismo instalador con la interfaz de Noxglow. `-installer.exe` es la descarga recomendada; `-setup.exe` es el mismo archivo porque lo usa el actualizador, que necesita su firma propia (minisign).
- Ningún instalador de Windows tiene firma de Authenticode: SmartScreen puede avisar "Windows protegió tu PC"; entrar en "Más información" y elegir "Ejecutar de todas formas". La firma minisign del actualizador no es firma de Authenticode.
- Quien tenga 0.1.0, 0.1.1, 0.1.2 o 0.1.3 en Windows recibe la actualización por el actualizador desde Ajustes > Extras.

## macOS y Linux

- Esta versión publica solo los instaladores de Windows porque el repositorio es privado y el CI no genera los paquetes de macOS ni Linux.

## Conocido

- macOS y Linux compilan en CI público pero tienen menos pruebas que Windows. La captura de audio para la luz de borde usa PipeWire o PulseAudio en Linux y ScreenCaptureKit en macOS; en macOS hay que conceder Grabación de pantalla en Ajustes del Sistema > Privacidad y seguridad.
- Grabar el video de la letra necesita ffmpeg instalado; la app avisa si falta.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
