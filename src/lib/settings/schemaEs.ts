import { locale } from "@/lib/i18n/index.svelte";
import type { Field } from "./schema";

const es: Record<string, string> = {
  "Glow around your screen that moves with the music.":
    "Un brillo alrededor de la pantalla que se mueve con la música.",
  "Edge light": "Luz de borde",
  "A light that hugs the edges of your screen.": "Una luz que abraza los bordes de tu pantalla.",
  "The look of the light. The preview above shows it live with a test beat, or with your music when something plays.":
    "El estilo de la luz. La vista previa de arriba la muestra en vivo con un ritmo de prueba, o con tu música cuando algo suena.",
  Neon: "Neón",
  Line: "Línea",
  Pulse: "Pulso",
  Comet: "Cometa",
  Equalizer: "Ecualizador",
  Rainbow: "Arcoíris",
  Corners: "Esquinas",
  "Double neon": "Neón doble",
  Snake: "Serpiente",
  Twin: "Gemelas",
  Fireflies: "Luciérnagas",
  Ripple: "Onda",
  Breath: "Respiro",
  "LED strip": "Tira LED",
  "Light leaks": "Destellos",
  Smoke: "Humo",
  Fire: "Fuego",
  Rain: "Lluvia",
  Lightning: "Rayos",
  Fireworks: "Fuegos artificiales",
  Hearts: "Corazones",
  Bubbles: "Burbujas",
  Stars: "Estrellas",
  Confetti: "Confeti",
  Notes: "Notas",
  Petals: "Pétalos",
  Butterflies: "Mariposas",
  Snow: "Nieve",
  "Lyrics ticker": "Letra corrida",
  "Which part of the screen glows.": "Qué parte de la pantalla brilla.",
  "All around": "Todo alrededor",
  Bottom: "Abajo",
  Top: "Arriba",
  "The light fades away while another app is in front, and comes back on the desktop.":
    "La luz se apaga mientras otra app está al frente y vuelve en el escritorio.",
  "Music Sync follows the beat, Flow moves on its own, Still holds a glowing rim.":
    "Con la música sigue el ritmo, Fluir se mueve sola y Quieta deja un borde encendido.",
  Flow: "Fluir",
  Still: "Quieta",
  "Music Sync": "Con la música",
  "How quiet a beat can be and still be felt.": "Qué tan suave puede ser un golpe y aun así notarse.",
  "How hard the light flares and lunges on a beat.":
    "Qué tan fuerte se enciende y salta la luz en cada golpe.",
  "How softly the light settles after a beat.": "Qué tan suave se calma la luz después de un golpe.",
  "How long the snakes are, and how slowly they thin away.":
    "Qué tan largas son las serpientes y qué tan lento se afinan.",
  "How wide the light is. Also sets the size of LEDs, particles and flames.":
    "Qué tan ancha es la luz. También define el tamaño de los LED, partículas y llamas.",
  "How far the soft glow spreads into the screen.": "Hasta dónde se extiende el brillo hacia la pantalla.",
  "How fast the light moves. The beat still drives the pulses.":
    "Qué tan rápido se mueve la luz. El ritmo sigue marcando los pulsos.",
  "How many sparks the light sheds.": "Cuántas chispas suelta la luz.",
  "One color all round, or two that meet halfway.":
    "Un color en todo el borde, o dos que se juntan a la mitad.",
  "1 color": "1 color",
  "2 colors": "2 colores",
  "Take the colors from the song's artwork, or pick your own below.":
    "Tomar los colores de la portada de la canción, o elegir los tuyos abajo.",
  Artwork: "Portada",
  "My colors": "Mis colores",
  Clock: "Reloj",
  "On the desktop": "En el escritorio",
  "Big clock on the desktop.": "Reloj grande en el escritorio.",
  "Show 17:30 instead of 5:30.": "Mostrar 17:30 en vez de 5:30.",
  "How tall the digits stand.": "Qué tan altos son los números.",
  "How thick the digits are.": "Qué tan gruesos son los números.",
  "How much color the glass digits take.": "Cuánto color toman los números de vidrio.",
  "Tint the clock with the playing song's artwork.": "Teñir el reloj con la portada de la canción que suena.",
  "The day above the time.": "El día arriba de la hora.",
  Playlist: "Lista",
  "The songs coming up, beside the Albums player.":
    "Las canciones que siguen, al lado del reproductor Albums.",
  Left: "Izquierda",
  Right: "Derecha",
  "Tray icon": "Ícono de la bandeja",
  "Show the playing song's artwork by the clock.":
    "Mostrar la portada de la canción que suena junto a la hora.",
  Rounded: "Redondeado",
  Circle: "Círculo",
  "A ring in the light's colors around the artwork.":
    "Un anillo con los colores de la luz alrededor de la portada.",
  "The ring swells with the beat while the light follows the music.":
    "El anillo late con el ritmo mientras la luz sigue la música.",
  "The floating player and its layout.": "El reproductor flotante y su diseño.",
  "Show the player on the desktop. Turn it off to keep only the light, clock and wallpaper.":
    "Mostrar el reproductor en el escritorio. Apágalo para dejar solo la luz, el reloj y el fondo.",
  "Each design arranges the covers, the song and the controls differently. Settings stay open while it switches.":
    "Cada diseño acomoda las portadas, la canción y los controles distinto. Los ajustes siguen abiertos mientras cambia.",
  "Albums dark": "Albums oscuro",
  "On: the first song you pick in Noxglow opens one extra browser tab and pauses the tab that was playing, so your playlist stays; every later pick reuses that same tab. Off: it replaces the song in the tab that is already playing.":
    "Encendido: la primera canción que elijas en Noxglow abre una pestaña nueva del navegador y pausa la que estaba sonando, así tu lista queda intacta; las siguientes usan esa misma pestaña. Apagado: reemplaza la canción en la pestaña que ya está sonando.",
  "How big the player and its albums are.": "Qué tan grandes son el reproductor y sus álbumes.",
  "How far the albums at the sides turn toward the middle.":
    "Cuánto giran hacia el centro los álbumes de los costados.",
  "How many albums show at each side of the one playing.":
    "Cuántos álbumes se ven a cada lado del que suena.",
  "How light the glass behind the player looks.": "Qué tan claro se ve el vidrio detrás del reproductor.",
  Screens: "Pantallas",
  "Where the player, the clock and the wallpaper live.": "Dónde van el reproductor, el reloj y el fondo.",
  "How the karaoke lyrics look and read.": "Cómo se ven y se leen las letras karaoke.",
  "Show synced lyrics on the desktop when the song has them.":
    "Mostrar la letra sincronizada en el escritorio cuando la canción la tiene.",
  "How each line appears. Auto picks one per song from its cover colors, tempo and how fast the words go.":
    "Cómo aparece cada línea. Automático elige uno por canción según los colores de la portada, el tempo y qué tan rápido van las palabras.",
  "Text size. Long lines shrink on their own so they never get cut.":
    "Tamaño del texto. Las líneas largas se achican solas para que nunca se corten.",
  "Look font keeps the font each look was made with.":
    "Fuente del estilo mantiene la fuente con la que se hizo cada estilo.",
  "Look font": "Fuente del estilo",
  "Adds a translated line under each lyric line.":
    "Agrega una línea traducida debajo de cada línea de la letra.",
  Off: "Apagado",
  "What plays behind everything.": "Lo que se ve detrás de todo.",
  "Noxglow draws behind your desktop icons while music plays.":
    "Noxglow dibuja detrás de los íconos del escritorio mientras suena música.",
  "The wallpaper you see while no song is playing. My wallpaper leaves the one from your system.":
    "El fondo que ves cuando no suena ninguna canción. Mi fondo deja el de tu sistema.",
  "Play the song's official video behind your desktop.":
    "Reproducir el video oficial de la canción detrás del escritorio.",
  "What shows when the song has no video: the cover blurred, a moving aurora or your normal wallpaper.":
    "Lo que se muestra cuando la canción no tiene video: la portada desenfocada, una aurora en movimiento o tu fondo normal.",
  "Blurred cover": "Portada desenfocada",
  "My wallpaper": "Mi fondo",
  "Song video uses each song clip. Add video loads an MP4, WebM or MOV of yours and loops it behind everything.":
    "Video de la canción usa el clip de cada canción. Agregar video carga un MP4, WebM o MOV tuyo y lo repite detrás de todo.",
  "While Wallpaper Engine is open you see its wallpaper, and Noxglow's comes back when it closes. Turn this off to always see Noxglow's.":
    "Mientras Wallpaper Engine esté abierto ves su fondo, y el de Noxglow vuelve cuando se cierra. Apágalo para ver siempre el de Noxglow.",
  "Darkens the wallpaper so the player and the lyrics stand out.":
    "Oscurece el fondo para que resalten el reproductor y la letra.",
  "Moving covers are saved so they start at once next time. Up to 500 MB, the oldest go first.":
    "Las portadas animadas se guardan para que arranquen al instante la próxima vez. Hasta 500 MB, las más viejas se borran primero.",
  "How the liquid glass bends the light.": "Cómo dobla la luz el vidrio líquido.",
  "Real refracting glass on panels. Off uses flat dark panels and saves GPU.":
    "Vidrio que refracta de verdad en los paneles. Apagado usa paneles oscuros planos y ahorra GPU.",
  "How much the glass bends what is behind it.": "Cuánto deforma el vidrio lo que hay detrás.",
  "Rainbow fringes on the glass edges.": "Bordes de arcoíris en el vidrio.",
  "Frosting of the glass. Higher reads better on busy videos.":
    "Esmerilado del vidrio. Más alto se lee mejor sobre videos cargados.",
  "Keep it smooth on laptops and battery.": "Que vaya fluido en laptops y con batería.",
  "What closes after a minute without music. Balanced closes the edge light and trims the player and the wallpaper. Maximum also hides the player until music plays or you open it from the tray.":
    "Qué se cierra después de un minuto sin música. Equilibrado cierra la luz de borde y aligera el reproductor y el fondo. Máximo además oculta el reproductor hasta que suene música o lo abras desde la bandeja.",
  Balanced: "Equilibrado",
  Maximum: "Máximo",
  "How much the player moves while music plays. Balanced lets looping effects play once and then hold still, and draws the lyrics at 30 fps. Light also skips transitions, blur on the lyrics and the glass distortion.":
    "Cuánto se mueve el reproductor mientras suena música. Equilibrado deja que los efectos en bucle corran una vez y después se quedan quietos, y dibuja la letra a 30 fps. Ligero además quita las transiciones, el desenfoque de la letra y la distorsión del vidrio.",
  Full: "Completo",
  Light: "Ligero",
  "Lighter effects when unplugged.": "Efectos más livianos sin el cargador.",
  "Pause everything while a game or video is fullscreen.":
    "Pausar todo mientras un juego o video está en pantalla completa.",
  "While Windows Energy saver is on, the light holds still instead of moving.":
    "Con el ahorro de energía de Windows activo, la luz se queda quieta en vez de moverse.",
  "The light goes out while the screen is locked.": "La luz se apaga mientras la pantalla está bloqueada.",
  "The player and the wallpaper share it instead of each loading its own.":
    "El reproductor y el fondo lo comparten en vez de cargar uno cada uno.",
  "Draw the edge light at half resolution. Looks almost the same, uses less GPU.":
    "Dibujar la luz de borde a media resolución. Se ve casi igual y usa menos GPU.",
  "Saves memory. The menu takes a moment the first time.":
    "Ahorra memoria. El menú tarda un poco la primera vez.",
  "Fade between local songs, in milliseconds. 0 is off.":
    "Fundido entre canciones locales, en milisegundos. 0 lo apaga.",
  "Highest frame rate for the animations.": "Máximo de cuadros por segundo para las animaciones.",
  "Send what you listen to to other apps and profiles.": "Manda lo que escuchas a otras apps y perfiles.",
  "Your saved and imported playlists.": "Tus listas guardadas e importadas.",
  "Control Noxglow from your phone.": "Controla Noxglow desde tu celular.",
  "Language, local music, stickers, extension and updates.":
    "Idioma, música local, stickers, extensión y actualizaciones.",
  "Big clock, 3D album carousel, Continue Playing list and the control bar.":
    "Reloj grande, carrusel 3D de álbumes, la lista Seguir escuchando y la barra de controles.",
  "Same as Albums with darker, smoky glass. Best on bright wallpapers.":
    "Igual que Albums con vidrio más oscuro y ahumado. Ideal para fondos claros.",
  "Loose covers, the side ones tilted, and progress as an arc of light below.":
    "Portadas sueltas, las de los costados inclinadas, y el progreso como un arco de luz abajo.",
  "The song on top of a row of covers, a soft light trail and a thin progress line.":
    "La canción arriba de una fila de portadas, una estela de luz suave y una línea fina de progreso.",
  "A big disc with a silver ring around the cover, albums stacked to the side.":
    "Un disco grande con un anillo plateado alrededor de la portada y los álbumes apilados al costado.",
  "Three covers in front of a round light, with your playlist right next to it.":
    "Tres portadas delante de una luz redonda, con tu lista justo al lado.",
  "The song as a page headline with a big cover and the albums in tiles.":
    "La canción como titular de página, con una portada grande y los álbumes en mosaico.",
  "Frosted glass panels floating in space: library, artist and the song.":
    "Paneles de vidrio esmerilado flotando: biblioteca, artista y la canción.",
  "A small square card with the artist photo, the song and the keys. You can drag it.":
    "Una tarjeta cuadrada chica con la foto del artista, la canción y los botones. Se puede arrastrar.",
  "A wide panel with an album wheel, the lyrics, a second video and the song.":
    "Un panel ancho con una rueda de álbumes, la letra, un segundo video y la canción.",
  "A tiny dark widget: cover, the words being sung and three keys. Draggable.":
    "Un widget oscuro y chiquito: portada, las palabras que se cantan y tres botones. Se puede arrastrar.",
  "Albums layout where the lyrics take over the center of the screen.":
    "El diseño Albums donde la letra ocupa el centro de la pantalla.",
};

export function say<T extends string | undefined>(text: T): T {
  if (text === undefined || locale.current !== "es") return text;
  return (es[text] ?? text) as T;
}

export function localField(field: Field): Field {
  if (locale.current !== "es") return field;
  const next = { ...field, title: say(field.title), hint: say(field.hint), heading: say(field.heading) };
  if (next.kind === "select")
    next.options = next.options.map((option) => ({ ...option, label: say(option.label) }));
  return next;
}
