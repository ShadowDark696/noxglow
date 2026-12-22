import { locale } from "@/lib/i18n/index.svelte";
import type { Field } from "./schema";

const es: Record<string, string> = {
  "The glow around your screen. The edge of this window shows it live.":
    "El brillo alrededor de tu pantalla. El borde de esta ventana lo muestra en vivo.",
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
  Fireworks: "Pirotecnia",
  Hearts: "Corazones",
  Bubbles: "Burbujas",
  Stars: "Estrellas",
  Confetti: "Confeti",
  Notes: "Notas",
  Petals: "Pétalos",
  Butterflies: "Mariposas",
  Snow: "Nieve",
  "Lyrics ticker": "Letra corrida",
  Color: "Color",
  "From the cover": "De la portada",
  "My colors": "Los míos",
  One: "Uno",
  "Two that blend": "Dos que se mezclan",
  Shape: "Forma",
  "All around": "Todo alrededor",
  Bottom: "Abajo",
  Top: "Arriba",
  "Also sets how big the LEDs, particles and flames are.":
    "También define el tamaño de los LED, las partículas y las llamas.",
  "How far it spreads into the screen.": "Hasta dónde se mete en la pantalla.",
  Movement: "Movimiento",
  "With the music": "Con la música",
  "On its own": "Por su cuenta",
  Still: "Quieta",
  "Higher also catches the quiet beats.": "Más alta también capta los golpes suaves.",
  "How hard the light jumps on each beat.": "Qué tan fuerte salta la luz en cada golpe.",
  "How gently it settles afterwards.": "Qué tan despacio se calma después.",
  "How many sparks it sheds.": "Cuántas chispas suelta.",
  "When it shows": "Cuándo se ve",
  "Goes out while another app is in front.": "Se apaga mientras otra app está al frente.",
  "The controls and covers on your desktop.": "Los controles y las portadas en tu escritorio.",
  "Albums dark": "Albums oscuro",
  "How far the side albums turn toward the middle.": "Cuánto giran hacia el centro los álbumes de los lados.",
  "The words, sung on your desktop.": "Las palabras, cantadas en tu escritorio.",
  "Show lyrics": "Mostrar la letra",
  "Auto picks one per song from its cover, its tempo and how fast the words go.":
    "Automático elige uno por canción según la portada, el tempo y qué tan rápido van las palabras.",
  "Same as the look": "La del estilo",
  "Long lines shrink on their own so they never get cut.":
    "Las líneas largas se achican solas para que nunca se corten.",
  "Adds a translated line under each line.": "Agrega la traducción debajo de cada línea.",
  Off: "Apagado",
  "What plays behind your icons.": "Lo que se ve detrás de tus íconos.",
  "Wallpaper that follows the music": "Fondo que sigue la música",
  "Plays the song's official video when there is one.": "Pone el video oficial de la canción cuando existe.",
  "Blurred cover": "Portada borrosa",
  "My wallpaper": "Mi fondo de siempre",
  "Darker makes the player and the lyrics stand out.": "Más oscuro hace resaltar el reproductor y la letra.",
  "Pick one of yours and it loops instead of the song video.":
    "Elige uno tuyo y se repite en lugar del video de la canción.",
  "Kept so they start at once next time. 500 MB at most.":
    "Se guardan para arrancar al instante la próxima vez. Máximo 500 MB.",
  "The clock, the song list and the rest of what sits on your desktop.":
    "El reloj, la lista de canciones y lo demás que vive en tu escritorio.",
  "Where the player, the clock and the wallpaper go.": "Aquí van el reproductor, el reloj y el fondo.",
  Clock: "Reloj",
  "Show the clock": "Mostrar el reloj",
  "How much color the glass digits take.": "Cuánto color toman los números de vidrio.",
  "Song list": "Lista de canciones",
  "What comes next, beside the player. Only in the Albums design.":
    "Lo que sigue, al lado del reproductor. Solo en el diseño Albums.",
  Left: "Izquierda",
  Right: "Derecha",
  "Tray icon": "Ícono de la bandeja",
  "The Noxglow icon, next to the Windows clock.": "El ícono de Noxglow, al lado del reloj de Windows.",
  Rounded: "Redondeado",
  Circle: "Círculo",
  "How the panels bend what is behind them.": "Cómo doblan los paneles lo que tienen detrás.",
  "Liquid glass": "Vidrio líquido",
  "Off uses flat dark panels and saves GPU.": "Apagado usa paneles oscuros lisos y ahorra GPU.",
  "More makes the text easier to read over a busy video.":
    "Más facilita leer el texto sobre un video cargado.",
  "Splits the light into colors at the edges.": "Separa la luz en colores en los bordes.",
  "Where the songs come from and how they play.": "De dónde salen las canciones y cómo suenan.",
  "Songs you pick here open in a tab of their own, so your playlist stays where it was. Off, they replace what is playing.":
    "Lo que elijas aquí se abre en su propia pestaña y tu lista se queda donde estaba. Apagado, reemplaza lo que suena.",
  "Only between songs from your own folders.": "Solo entre canciones de tus carpetas.",
  "Yours, the ones you bring in and the ones that fill themselves.":
    "Las tuyas, las que traes y las que se llenan solas.",
  "Tell other apps what you are listening to.": "Cuéntales a otras apps lo que escuchas.",
  "From your phone, your friends or the TV.": "Desde tu celular, con amigos o en la TV.",
  "For laptops, old GPUs and full screen games.":
    "Para portátiles, gráficas viejas y juegos a pantalla completa.",
  "Balanced stops the endless loops. Light also drops transitions, blur and distortion.":
    "Equilibrada detiene los bucles sin fin. Ligera además quita transiciones, desenfoque y distorsión.",
  Full: "Completa",
  Balanced: "Equilibrada",
  Light: "Ligera",
  "After a minute of silence. Moderate closes the wallpaper and the light. Maximum also hides the player.":
    "Tras un minuto en silencio. Moderado cierra el fondo y la luz. Máximo además esconde el reproductor.",
  Moderate: "Moderado",
  Maximum: "Máximo",
  "When it steps aside": "Cuándo se aparta",
  "Pauses everything while a game or a movie fills the screen.":
    "Pausa todo mientras un juego o una película llena la pantalla.",
  "Fine tuning": "Ajuste fino",
  "Looks almost the same and uses less GPU.": "Se ve casi igual y usa menos GPU.",
  "The player and the wallpaper share it instead of each loading its own.":
    "El reproductor y el fondo lo comparten en vez de cargar uno cada uno.",
  "Saves memory. The menu takes a moment the first time.":
    "Ahorra memoria. El menú tarda un poco la primera vez.",
  "Language, startup, shortcuts and updates.": "Idioma, inicio, atajos y actualizaciones.",
  "Big clock, 3D album carousel, Continue Playing list and the control bar.":
    "Reloj grande, carrusel 3D de álbumes, la lista Seguir escuchando y la barra de controles.",
  "Same as Albums with darker, smoky glass. Best on bright wallpapers.":
    "Igual que Albums con vidrio más oscuro y ahumado. Ideal para fondos claros.",
  "Loose covers, the side ones tilted, and progress as an arc of light below.":
    "Portadas sueltas, las de los lados inclinadas, y el progreso como un arco de luz abajo.",
  "The song on top of a row of covers, a soft light trail and a thin progress line.":
    "La canción arriba de una fila de portadas, una estela de luz suave y una línea fina de progreso.",
  "A big disc with a silver ring around the cover, albums stacked to the side.":
    "Un disco grande con un anillo plateado alrededor de la portada y los álbumes apilados al lado.",
  "Three covers in front of a round light, with your playlist right next to it.":
    "Tres portadas delante de una luz redonda, con tu lista justo al lado.",
  "The song as a page headline with a big cover and the albums in tiles.":
    "La canción como titular de página, con una portada grande y los álbumes en mosaico.",
  "Frosted glass panels floating in space: library, artist and the song.":
    "Paneles de vidrio esmerilado flotando: biblioteca, artista y la canción.",
  "A small square card with the artist photo, the song and the keys. You can drag it.":
    "Una tarjeta cuadrada pequeña con la foto del artista, la canción y los botones. Se puede arrastrar.",
  "A wide panel with an album wheel, the lyrics, a second video and the song.":
    "Un panel ancho con una rueda de álbumes, la letra, un segundo video y la canción.",
  "A tiny dark widget: cover, the words being sung and three keys. Draggable.":
    "Un widget oscuro y diminuto: portada, las palabras que se cantan y tres botones. Se puede arrastrar.",
  "Albums layout where the lyrics take over the center of the screen.":
    "El diseño Albums donde la letra ocupa el centro de la pantalla.",
};

export function hasSpanish(text: string): boolean {
  return text in es;
}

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
