const RATE = 44100;
const LEVEL = 0.2;

type Mode = readonly [ratio: number, loud: number, hold: number];

const KALIMBA: Mode[] = [
  [1, 1, 1],
  [2, 0.1, 0.5],
  [3, 0.05, 0.3],
  [5.9, 0.07, 0.07],
];
const GLASS: Mode[] = [
  [1, 1, 1],
  [2, 0.28, 0.7],
  [3, 0.06, 0.4],
  [4, 0.09, 0.3],
];
const MARIMBA: Mode[] = [
  [1, 1, 1],
  [3.93, 0.16, 0.22],
  [9.2, 0.04, 0.07],
];
const BOX: Mode[] = [
  [1, 1, 1],
  [2, 0.3, 0.6],
  [3, 0.12, 0.35],
  [6.27, 0.08, 0.1],
];

export interface Sample {
  buffer: AudioBuffer;
  note: number;
}

export function pitch(note: number): number {
  return 440 * 2 ** ((note - 69) / 12);
}

function level(buffer: AudioBuffer): AudioBuffer {
  const sides = Array.from({ length: buffer.numberOfChannels }, (_, index) => buffer.getChannelData(index));
  const window = Math.floor(RATE * 0.05);
  const power = (at: number): number =>
    sides.reduce((sum, side) => sum + (side[at] ?? 0) ** 2, 0) / sides.length;
  let sum = 0;
  let most = 1e-9;
  for (let i = 0; i < buffer.length; i++) {
    sum += power(i) - (i >= window ? power(i - window) : 0);
    most = Math.max(most, sum / window);
  }
  const gain = LEVEL / Math.sqrt(most);
  for (const side of sides) for (let i = 0; i < side.length; i++) side[i] = (side[i] ?? 0) * gain;
  return buffer;
}

async function bake(seconds: number, paint: (context: OfflineAudioContext) => void): Promise<AudioBuffer> {
  const context = new OfflineAudioContext(2, Math.ceil(seconds * RATE), RATE);
  paint(context);
  return level(await context.startRendering());
}

function shape(context: OfflineAudioContext, peak: number, attack: number, tail: number): GainNode {
  const node = context.createGain();
  node.gain.setValueAtTime(0, 0);
  node.gain.linearRampToValueAtTime(peak, attack);
  node.gain.exponentialRampToValueAtTime(peak * 0.0005, attack + tail);
  node.gain.linearRampToValueAtTime(0, attack + tail + 0.02);
  return node;
}

function noise(context: OfflineAudioContext): AudioBufferSourceNode {
  const source = context.createBufferSource();
  const buffer = context.createBuffer(2, context.length, RATE);
  for (let channel = 0; channel < 2; channel++) {
    const data = buffer.getChannelData(channel);
    for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
  }
  source.buffer = buffer;
  source.start();
  return source;
}

function filter(
  context: OfflineAudioContext,
  type: BiquadFilterType,
  frequency: number,
  sharp = 0.5,
): BiquadFilterNode {
  const node = context.createBiquadFilter();
  node.type = type;
  node.frequency.value = frequency;
  node.Q.value = sharp;
  return node;
}

function aside(context: OfflineAudioContext, pan: number): StereoPannerNode {
  const node = context.createStereoPanner();
  node.pan.value = pan;
  node.connect(context.destination);
  return node;
}

function knock(context: OfflineAudioContext, loud: number, tone: number, tail: number): void {
  noise(context)
    .connect(filter(context, "lowpass", tone))
    .connect(shape(context, loud, 0.002, tail))
    .connect(context.destination);
}

function struck(modes: Mode[], ring: number, attack: number, body = 0) {
  return (note: number): Promise<AudioBuffer> => {
    const length = ring * 2 ** ((72 - note) / 30);
    return bake(length + attack + 0.05, (context) => {
      for (const side of [-1, 1]) {
        const out = aside(context, side * 0.45);
        for (const [ratio, loud, hold] of modes) {
          if (pitch(note) * ratio > 12000) continue;
          const voice = context.createOscillator();
          voice.frequency.value = pitch(note) * ratio;
          voice.detune.value = side * 1.4;
          voice.connect(shape(context, 0.3 * loud, attack, length * hold)).connect(out);
          voice.start();
        }
      }
      if (body > 0) knock(context, body, 700, 0.05);
    });
  };
}

function felt(note: number): Promise<AudioBuffer> {
  const ring = 2.4 * 2 ** ((60 - note) / 26);
  return bake(ring + 0.06, (context) => {
    for (const side of [-1, 1]) {
      const out = aside(context, side * 0.4);
      for (let n = 1; n <= 9; n++) {
        const tone = pitch(note) * n * Math.sqrt(1 + 0.0004 * n * n);
        if (tone > 9000) break;
        const voice = context.createOscillator();
        voice.frequency.value = tone;
        voice.detune.value = side * 1.1;
        voice.connect(shape(context, 0.32 / n ** 1.9, 0.006, ring / (1 + 0.42 * (n - 1)))).connect(out);
        voice.start();
      }
    }
    knock(context, 0.16, 420, 0.07);
  });
}

function harp(note: number): AudioBuffer {
  const ring = 1.9 * 2 ** ((64 - note) / 24);
  const length = Math.ceil((ring * 0.8 + 0.05) * RATE);
  const buffer = new AudioBuffer({ length, numberOfChannels: 2, sampleRate: RATE });
  const burst = Float32Array.from({ length: Math.ceil(RATE / pitch(note)) }, () => Math.random() * 2 - 1);
  for (let pass = 0; pass < 3; pass++) {
    let soft = burst.at(-1) ?? 0;
    for (let i = 0; i < burst.length; i++) {
      soft += ((burst[i] ?? 0) - soft) * 0.34;
      burst[i] = soft;
    }
  }
  const middle = burst.reduce((sum, value) => sum + value, 0) / burst.length;
  for (let channel = 0; channel < 2; channel++) {
    const data = buffer.getChannelData(channel);
    const tone = pitch(note) * (channel ? 1.0006 : 0.9994);
    const period = RATE / tone;
    const whole = Math.floor(period - 0.7);
    const part = period - whole - 0.5;
    const bend = (1 - part) / (1 + part);
    const keep = 10 ** (-3 / (ring * tone));
    let low = 0;
    let bent = 0;
    for (let i = 0; i < length; i++) {
      const next = 0.5 * ((data[i - whole] ?? 0) + (data[i - whole - 1] ?? 0));
      bent = bend * next + low - bend * bent;
      low = next;
      data[i] = (i < burst.length ? (burst[i] ?? 0) - middle : 0) + keep * bent;
    }
    const fade = Math.floor(RATE * 0.2);
    for (let i = 0; i < fade; i++) data[length - 1 - i] = ((data[length - 1 - i] ?? 0) * i) / fade;
    for (let i = 0; i < 90; i++) data[i] = ((data[i] ?? 0) * i) / 90;
  }
  return level(buffer);
}

function warm(note: number): Promise<AudioBuffer> {
  return bake(2.1, (context) => {
    const swell = shape(context, 0.4, 0.09, 1.9);
    const soft = filter(context, "lowpass", 500, 0.4);
    soft.frequency.setValueAtTime(420, 0);
    soft.frequency.linearRampToValueAtTime(1500, 0.16);
    soft.frequency.exponentialRampToValueAtTime(320, 1.6);
    soft.connect(swell).connect(context.destination);
    for (const [ratio, drift, pan, loud] of [
      [1, -7, -0.7, 0.5],
      [1, 6, 0.7, 0.5],
      [1, 0, 0, 0.35],
      [0.5, 2, 0, 0.3],
    ] as const) {
      const voice = context.createOscillator();
      const gain = context.createGain();
      const side = context.createStereoPanner();
      voice.type = ratio === 1 ? "sawtooth" : "triangle";
      voice.frequency.value = pitch(note) * ratio;
      voice.detune.value = drift;
      gain.gain.value = loud;
      side.pan.value = pan;
      voice.connect(gain).connect(side).connect(soft);
      voice.start();
    }
  });
}

function flute(note: number): Promise<AudioBuffer> {
  return bake(1.35, (context) => {
    const breath = shape(context, 0.5, 0.07, 1.2);
    const wave = context.createOscillator();
    const depth = context.createGain();
    wave.frequency.value = 4.8;
    depth.gain.setValueAtTime(0, 0.2);
    depth.gain.linearRampToValueAtTime(7, 0.6);
    wave.connect(depth);
    wave.start();
    breath.connect(context.destination);
    for (const [ratio, loud, drift] of [
      [1, 0.6, -2],
      [1, 0.4, 3],
      [2, 0.14, 0],
      [3, 0.05, 0],
    ] as const) {
      const voice = context.createOscillator();
      const gain = context.createGain();
      voice.frequency.value = pitch(note) * ratio;
      voice.detune.value = drift;
      gain.gain.value = loud;
      depth.connect(voice.detune);
      voice.connect(gain).connect(breath);
      voice.start();
    }
    noise(context)
      .connect(filter(context, "bandpass", pitch(note) * 2, 1.5))
      .connect(shape(context, 0.09, 0.03, 0.3))
      .connect(context.destination);
  });
}

function sub(): Promise<AudioBuffer> {
  return bake(0.6, (context) => {
    const voice = context.createOscillator();
    voice.frequency.setValueAtTime(92, 0);
    voice.frequency.exponentialRampToValueAtTime(pitch(36), 0.09);
    voice.connect(shape(context, 0.8, 0.008, 0.52)).connect(context.destination);
    voice.start();
  });
}

function tap(note: number): Promise<AudioBuffer> {
  return bake(0.12, (context) => {
    const voice = context.createOscillator();
    voice.frequency.setValueAtTime(pitch(note) * 1.25, 0);
    voice.frequency.exponentialRampToValueAtTime(pitch(note), 0.02);
    voice.connect(shape(context, 0.4, 0.002, 0.07)).connect(context.destination);
    voice.start();
    knock(context, 0.35, 1900, 0.022);
  });
}

function air(): Promise<AudioBuffer> {
  return bake(0.75, (context) => {
    const mouth = filter(context, "bandpass", 420, 0.6);
    mouth.frequency.setValueAtTime(420, 0);
    mouth.frequency.exponentialRampToValueAtTime(1300, 0.3);
    mouth.frequency.exponentialRampToValueAtTime(500, 0.7);
    noise(context)
      .connect(mouth)
      .connect(filter(context, "lowpass", 2600))
      .connect(shape(context, 0.6, 0.2, 0.48))
      .connect(context.destination);
  });
}

function rim(): Promise<AudioBuffer> {
  return bake(4, (context) => {
    for (const [note, loud, pan, speed] of [
      [60, 0.5, -0.5, 0.25],
      [67, 0.4, 0.5, 0.5],
      [72, 0.16, -0.2, 0.75],
      [79, 0.05, 0.3, 0.5],
    ] as const) {
      const voice = context.createOscillator();
      const gain = context.createGain();
      const wave = context.createOscillator();
      const depth = context.createGain();
      voice.frequency.value = Math.round(pitch(note) * 4) / 4;
      gain.gain.value = loud;
      wave.frequency.value = speed;
      depth.gain.value = loud * 0.4;
      wave.connect(depth).connect(gain.gain);
      wave.start();
      voice.connect(gain).connect(aside(context, pan));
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
  const length = Math.floor(sampleRate * 2.6);
  const wait = Math.floor(sampleRate * 0.018);
  const buffer = new AudioBuffer({ length, numberOfChannels: 2, sampleRate });
  for (let channel = 0; channel < 2; channel++) {
    const data = buffer.getChannelData(channel);
    let soft = 0;
    for (let i = wait; i < length; i++) {
      const left = 1 - i / length;
      const fade = Math.exp((-5.2 * i) / length) * left;
      soft += ((Math.random() * 2 - 1) * fade - soft) * (0.08 + 0.34 * left ** 2);
      data[i] = soft;
    }
  }
  return buffer;
}

const RECIPES = {
  felt: [[48, 60, 72, 84], felt],
  kalimba: [[60, 72, 84], struck(KALIMBA, 1.1, 0.003, 0.1)],
  glass: [[72, 84, 93], struck(GLASS, 1.7, 0.006)],
  marimba: [[48, 60, 72], struck(MARIMBA, 0.55, 0.003, 0.14)],
  box: [[72, 84], struck(BOX, 1.2, 0.002)],
  harp: [[52, 64, 76], harp],
  warm: [[48, 60, 72], warm],
  flute: [[60, 69, 79], flute],
  sub: [[36], sub],
  tap: [[67], tap],
  air: [[72], air],
} as const satisfies Record<
  string,
  readonly [readonly number[], (note: number) => AudioBuffer | Promise<AudioBuffer>]
>;

export type Name = keyof typeof RECIPES;

export interface Kit {
  tones: Record<Name, Sample[]>;
  rub: AudioBuffer;
  flow: AudioBuffer;
}

export async function buildKit(): Promise<Kit> {
  const [rub, ...made] = await Promise.all([
    rim(),
    ...Object.entries(RECIPES).map(async ([name, [notes, make]]) => {
      const samples = await Promise.all(notes.map(async (note) => ({ buffer: await make(note), note })));
      return [name, samples] as const;
    }),
  ]);
  return { tones: Object.fromEntries(made) as Record<Name, Sample[]>, rub, flow: current() };
}
