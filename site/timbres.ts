const RATE = 44100;
const LEVEL = 0.2;

type Mode = readonly [ratio: number, loud: number, hold: number];

const GLASS: Mode[] = [
  [1, 1, 1],
  [2.32, 0.34, 0.55],
  [4.25, 0.15, 0.32],
  [6.63, 0.06, 0.18],
  [9.38, 0.025, 0.1],
];
const TINES: Mode[] = [
  [1, 1, 1],
  [2, 0.12, 0.4],
  [5.4, 0.2, 0.1],
  [8.9, 0.07, 0.05],
];
const WOOD: Mode[] = [
  [1, 1, 1],
  [2.6, 0.42, 0.5],
  [4.1, 0.16, 0.3],
];
const METAL: Mode[] = [
  [1, 0.8, 1],
  [1.48, 0.5, 0.75],
  [2.11, 0.3, 0.5],
  [2.9, 0.14, 0.3],
];
const BRONZE: Mode[] = [
  [1, 1, 1],
  [1.52, 0.55, 0.8],
  [2, 0.45, 0.7],
  [2.74, 0.28, 0.45],
  [3.6, 0.15, 0.3],
];
const STAR: Mode[] = [
  [1, 1, 1],
  [2.76, 0.22, 0.4],
];

export interface Tone {
  buffer: AudioBuffer;
  note: number;
}

export function pitch(note: number): number {
  return 440 * 2 ** ((note - 69) / 12);
}

function level(buffer: AudioBuffer): AudioBuffer {
  const data = buffer.getChannelData(0);
  const window = Math.floor(RATE * 0.05);
  let sum = 0;
  let most = 1e-9;
  for (let i = 0; i < data.length; i++) {
    sum += (data[i] ?? 0) ** 2 - (i >= window ? (data[i - window] ?? 0) ** 2 : 0);
    most = Math.max(most, sum / window);
  }
  const gain = LEVEL / Math.sqrt(most);
  for (let i = 0; i < data.length; i++) data[i] = (data[i] ?? 0) * gain;
  return buffer;
}

async function bake(seconds: number, paint: (context: OfflineAudioContext) => void): Promise<AudioBuffer> {
  const context = new OfflineAudioContext(1, Math.ceil(seconds * RATE), RATE);
  paint(context);
  return level(await context.startRendering());
}

function shape(context: OfflineAudioContext, peak: number, attack: number, tail: number): GainNode {
  const node = context.createGain();
  node.gain.setValueAtTime(0, 0);
  node.gain.linearRampToValueAtTime(peak, attack);
  node.gain.exponentialRampToValueAtTime(0.0001, attack + tail);
  node.gain.linearRampToValueAtTime(0, attack + tail + 0.01);
  return node;
}

function noise(context: OfflineAudioContext): AudioBufferSourceNode {
  const source = context.createBufferSource();
  const buffer = context.createBuffer(1, context.length, RATE);
  const data = buffer.getChannelData(0);
  for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
  source.buffer = buffer;
  source.start();
  return source;
}

function band(context: OfflineAudioContext, frequency: number, sharp: number): BiquadFilterNode {
  const filter = context.createBiquadFilter();
  filter.type = "bandpass";
  filter.frequency.value = frequency;
  filter.Q.value = sharp;
  return filter;
}

function struck(
  modes: Mode[],
  note: number,
  ring: number,
  contact = 0,
  attack = 0.0015,
): Promise<AudioBuffer> {
  return bake(ring + 0.05, (context) => {
    for (const [ratio, loud, hold] of modes) {
      if (pitch(note) * ratio > 15000) continue;
      for (const drift of [-1.6, 1.9]) {
        const voice = context.createOscillator();
        voice.frequency.value = pitch(note) * ratio;
        voice.detune.value = drift;
        voice.connect(shape(context, 0.3 * loud, attack, ring * hold)).connect(context.destination);
        voice.start();
      }
    }
    if (contact > 0)
      noise(context)
        .connect(band(context, 1700, 0.9))
        .connect(shape(context, contact, 0.001, 0.014))
        .connect(context.destination);
  });
}

function sweep(from: number, to: number, glide: number, tail: number): Promise<AudioBuffer> {
  return bake(tail + 0.05, (context) => {
    const voice = context.createOscillator();
    voice.frequency.setValueAtTime(from, 0);
    voice.frequency.exponentialRampToValueAtTime(to, glide);
    voice.connect(shape(context, 0.8, 0.004, tail)).connect(context.destination);
    voice.start();
  });
}

function neon(note: number): Promise<AudioBuffer> {
  return bake(0.75, (context) => {
    const filter = context.createBiquadFilter();
    filter.type = "lowpass";
    filter.Q.value = 5;
    filter.frequency.setValueAtTime(1900, 0);
    filter.frequency.exponentialRampToValueAtTime(260, 0.38);
    filter.connect(shape(context, 0.4, 0.004, 0.68)).connect(context.destination);
    for (const [ratio, drift] of [
      [1, -6],
      [1, 7],
      [0.5, 0],
    ] as const) {
      const voice = context.createOscillator();
      voice.type = ratio === 1 ? "sawtooth" : "square";
      voice.frequency.value = pitch(note) * ratio;
      voice.detune.value = drift;
      voice.connect(filter);
      voice.start();
    }
  });
}

function sung(note: number): Promise<AudioBuffer> {
  return bake(1.05, (context) => {
    const throat = context.createGain();
    const wave = context.createOscillator();
    const depth = context.createGain();
    wave.frequency.value = 5.4;
    depth.gain.value = 9;
    wave.connect(depth);
    wave.start();
    for (const drift of [-8, 0, 9]) {
      const voice = context.createOscillator();
      voice.type = "sawtooth";
      voice.frequency.value = pitch(note);
      voice.detune.value = drift;
      depth.connect(voice.detune);
      voice.connect(throat);
      voice.start();
    }
    const mouth = shape(context, 0.7, 0.05, 0.94);
    for (const [frequency, loud] of [
      [620, 1],
      [1080, 0.5],
      [2600, 0.07],
    ] as const) {
      const gain = context.createGain();
      gain.gain.value = loud;
      throat
        .connect(band(context, frequency, 7))
        .connect(gain)
        .connect(mouth);
    }
    mouth.connect(context.destination);
  });
}

function air(from: number, to: number, attack: number, tail: number, sharp: number): Promise<AudioBuffer> {
  return bake(attack + tail + 0.05, (context) => {
    const filter = band(context, from, sharp);
    filter.frequency.setValueAtTime(from, 0);
    filter.frequency.exponentialRampToValueAtTime(to, attack + tail);
    noise(context)
      .connect(filter)
      .connect(shape(context, 0.7, attack, tail))
      .connect(context.destination);
  });
}

function rim(): Promise<AudioBuffer> {
  return bake(4, (context) => {
    const swell = context.createGain();
    swell.gain.value = 0.6;
    swell.connect(context.destination);
    for (const [speed, depth] of [
      [5.25, 0.14],
      [0.5, 0.18],
    ] as const) {
      const wave = context.createOscillator();
      const amount = context.createGain();
      wave.frequency.value = speed;
      amount.gain.value = depth;
      wave.connect(amount).connect(swell.gain);
      wave.start();
    }
    for (const [tone, loud] of [
      [392, 0.6],
      [392.5, 0.5],
      [784, 0.16],
      [1176, 0.05],
    ] as const) {
      const voice = context.createOscillator();
      const gain = context.createGain();
      voice.frequency.value = tone;
      gain.gain.value = loud;
      voice.connect(gain).connect(swell);
      voice.start();
    }
  });
}

function current(): AudioBuffer {
  const length = RATE * 4;
  const seam = RATE / 2;
  const raw = new Float32Array(length + seam);
  let low = 0;
  for (let i = 0; i < raw.length; i++) {
    low = low * 0.985 + (Math.random() * 2 - 1) * 0.06;
    raw[i] = low;
  }
  const buffer = new AudioBuffer({ length, sampleRate: RATE });
  const data = buffer.getChannelData(0);
  for (let i = 0; i < length; i++) {
    const mix = Math.min(i / seam, 1);
    data[i] = (raw[i] ?? 0) * Math.sqrt(mix) + (i < seam ? (raw[length + i] ?? 0) * Math.sqrt(1 - mix) : 0);
  }
  return level(buffer);
}

export function hall(sampleRate: number): AudioBuffer {
  const length = Math.floor(sampleRate * 1.9);
  const buffer = new AudioBuffer({ length, numberOfChannels: 2, sampleRate });
  for (let channel = 0; channel < 2; channel++) {
    const data = buffer.getChannelData(channel);
    let soft = 0;
    for (let i = 0; i < length; i++) {
      const left = 1 - i / length;
      soft += ((Math.random() * 2 - 1) * left ** 3 - soft) * (0.12 + 0.45 * left ** 2);
      data[i] = soft;
    }
  }
  return buffer;
}

const RECIPES = {
  bell: [84, () => struck(GLASS, 84, 1.9)],
  tick: [91, () => struck(GLASS, 91, 0.2)],
  star: [93, () => struck(STAR, 93, 0.45)],
  tine: [72, () => struck(TINES, 72, 0.95, 0.12)],
  wood: [67, () => struck(WOOD, 67, 0.17, 0.25)],
  coin: [86, () => struck(METAL, 86, 1.1, 0.05)],
  gong: [43, () => struck(BRONZE, 43, 3.4, 0, 0.012)],
  drop: [76, () => sweep(430, 900, 0.06, 0.1)],
  bubble: [72, () => sweep(300, 1250, 0.1, 0.14)],
  thump: [36, () => sweep(118, 52, 0.12, 0.5)],
  neon: [60, () => neon(60)],
  voice: [64, () => sung(64)],
  breath: [72, () => air(700, 1500, 0.07, 0.2, 1.2)],
  flick: [72, () => air(2300, 800, 0.003, 0.07, 1.4)],
} as const satisfies Record<string, readonly [number, () => Promise<AudioBuffer>]>;

export type Name = keyof typeof RECIPES;

export interface Kit {
  tones: Record<Name, Tone>;
  rub: AudioBuffer;
  flow: AudioBuffer;
}

export async function buildKit(): Promise<Kit> {
  const [rub, ...made] = await Promise.all([
    rim(),
    ...Object.entries(RECIPES).map(
      async ([name, [note, make]]) => [name, { buffer: await make(), note }] as const,
    ),
  ]);
  return { tones: Object.fromEntries(made) as Record<Name, Tone>, rub, flow: current() };
}
