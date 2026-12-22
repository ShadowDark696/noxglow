Noxglow 0.1.7: instalador nuevo, carpetas que se actualizan solas y paquetes de macOS y Linux.

## Nuevo

- Instalador de Windows rediseñado, en español o inglés según el idioma del sistema.
- Las carpetas de música se vigilan: lo que agregas, renombras o borras aparece en la biblioteca sin volver a escanear.
- Abre un archivo de audio con Noxglow y suena.
- Ajustes: idioma de la app e iniciar con Windows.
- Reproduce ALAC (`.m4a` sin pérdida).

## Arreglos

- Al terminar una canción local, la app pasa a la siguiente también con el fundido en 0. Con Repetir una repite la misma y con Repetir todo da la vuelta a la cola.
- Los archivos dañados se saltan en vez de parar la cola.
- La luz de borde y el fondo ya no se quedan congelados.
- Las letras `.lrc` en ANSI o UTF-16 se leen bien, y las gigantes ya no traban la app.

## macOS y Linux

- Paquetes de macOS (`.dmg`, Apple Silicon) y de Linux (`.deb`, `.rpm` y `.AppImage`). Se generan en CI y tienen menos pruebas manuales que Windows.
- La luz de borde captura el audio con ScreenCaptureKit en macOS (pide permiso de Grabación de pantalla) y con PipeWire o PulseAudio en Linux.

## Al instalar en Windows

- Descarga `Noxglow_x.y.z_x64-installer.exe`. `-setup.exe` es el mismo archivo y existe para el actualizador.
- No tiene firma de Authenticode: SmartScreen puede avisar "Windows protegió tu PC"; entra en "Más información" y elige "Ejecutar de todas formas".
- Si una versión anterior no encuentra esta actualización, instálala a mano una vez.

## Conocido

- Grabar el video de la letra necesita ffmpeg instalado; la app avisa si falta.

[Code signing policy](https://github.com/ShadowDark696/noxglow/blob/master/CODE_SIGNING_POLICY.md)
