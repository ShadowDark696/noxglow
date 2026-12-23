const RATE = 44100;
const MODES = [
  [1, 1, 1],
  [2.32, 0.34, 0.55],
  [4.25, 0.15, 0.32],
  [6.63, 0.06, 0.18],
  [9.38, 0.025, 0.1],
] as const;
const SCALE = [0, 2, 4, 7, 9];
const ARRIVALS = [
  [60, 67, 72, 79],
  [57, 64, 72, 76],
  [53, 60, 69, 76],
  [55, 62, 71, 74],
  [60, 64, 71, 79],
  [60, 79, 84, 91],
  [48, 55, 60, 64, 67, 72, 79],
];
const LETTERS = [67, 72, 74, 76, 79, 84];
const MEMORY = "noxglow-sound";

interface Tone {
  buffer: AudioBuffer;
  note: number;
}

export interface Kit {
  bell: Tone;
  tick: Tone;
  drop: Tone;
  thump: Tone;
  rub: AudioBuffer;
  flow: AudioBuffer;
}

interface Hit {
  note: number;
  loud: number;
  pan?: number;
  wet?: number;
  late?: number;
}

function pitch(note: number): number {
  return 440 * 2 ** ((note - 69) / 12);
}

export function step(index: number, root = 72): number {
  const octave = Math.floor(index / SCALE.length);
  return root + octave * 12 + (SCALE[index - octave * SCALE.length] ?? 0);
}

function bake(seconds: number, paint: (context: OfflineAudioContext) => void): Promise<AudioBuffer> {
  const context = new OfflineAudioContext(1, Math.ceil(seconds * RATE), RATE);
  paint(context);
  return context.startRendering();
}

function fade(gain: AudioParam, peak: number, attack: number, tail: number): void {
  gain.setValueAtTime(0, 0);
  gain.linearRampToValueAtTime(peak, attack);
  gain.exponentialRampToValueAtTime(0.0001, attack + tail);
  gain.linearRampToValueAtTime(0, attack + tail + 0.01);
}

function glass(note: number, ring: number, bright: number): Promise<AudioBuffer> {
  return bake(ring + 0.05, (context) => {
    for (const [ratio, loud, hold] of MODES) {
      if (pitch(note) * ratio > 15000) continue;
      for (const drift of [-1.6, 1.9]) {
        const voice = context.createOscillator();
        const gain = context.createGain();
        voice.frequency.value = pitch(note) * ratio;
        voice.detune.value = drift;
        fade(gain.gain, 0.32 * loud * (ratio > 1 ? bright : 1), 0.0015, ring * hold);
        voice.connect(gain).connect(context.destination);
        voice.start();
      }
    }
  });
}

function sweep(from: number, to: number, glide: number, tail: number): Promise<AudioBuffer> {
  return bake(tail + 0.05, (context) => {
    const voice = context.createOscillator();
    const gain = context.createGain();
    voice.frequency.setValueAtTime(from, 0);
    voice.frequency.exponentialRampToValueAtTime(to, glide);
    fade(gain.gain, 0.8, 0.004, tail);
    voice.connect(gain).connect(context.destination);
    voice.start();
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
  return buffer;
}

function hall(sampleRate: number): AudioBuffer {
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

export async function buildKit(): Promise<Kit> {
  const [bell, tick, drop, thump, rub] = await Promise.all([
    glass(84, 1.9, 1),
    glass(91, 0.2, 0.8),
    sweep(430, 900, 0.06, 0.1),
    sweep(118, 52, 0.12, 0.5),
    rim(),
  ]);
  return {
    bell: { buffer: bell, note: 84 },
    tick: { buffer: tick, note: 91 },
    drop: { buffer: drop, note: 76 },
    thump: { buffer: thump, note: 36 },
    rub,
    flow: current(),
  };
}

export class Voices {
  private readonly bus: GainNode;
  private readonly send: GainNode;
  private readonly rubbed: GainNode;
  private readonly rubbing: AudioBufferSourceNode;
  private readonly stream: GainNode;
  private readonly bend: BiquadFilterNode;
  private alive = 0;
  private lastStep = 0;

  constructor(
    private readonly context: BaseAudioContext,
    private readonly kit: Kit,
  ) {
    const space = context.createConvolver();
    const guard = context.createDynamicsCompressor();
    this.bus = context.createGain();
    this.send = context.createGain();
    this.rubbed = context.createGain();
    this.stream = context.createGain();
    this.bend = context.createBiquadFilter();
    space.buffer = hall(context.sampleRate);
    guard.threshold.value = -9;
    guard.ratio.value = 12;
    guard.attack.value = 0.002;
    guard.release.value = 0.12;
    this.send.connect(space).connect(this.bus);
    this.bus.connect(guard).connect(context.destination);
    this.rubbed.gain.value = 0;
    this.stream.gain.value = 0;
    this.bend.type = "bandpass";
    this.bend.Q.value = 0.8;
    this.bend.frequency.value = 240;
    this.rubbing = this.loop(kit.rub);
    this.rubbing.connect(this.rubbed);
    this.rubbed.connect(this.bus);
    this.rubbed.connect(this.send);
    this.loop(kit.flow).connect(this.bend).connect(this.stream).connect(this.bus);
  }

  volume(level: number, glide = 0.05): void {
    this.bus.gain.setTargetAtTime(level, this.context.currentTime, glide);
  }

  hover(index: number, pan: number): void {
    this.strike(this.kit.tick, { note: step(index % 7, 84), loud: 0.3, pan, wet: 0.35 });
  }

  word(index: number, pan: number): void {
    this.strike(this.kit.drop, { note: step(index % 9), loud: 0.34, pan, wet: 0.5 });
  }

  press(pan: number): void {
    this.strike(this.kit.thump, { note: 43, loud: 0.4, pan });
    this.strike(this.kit.tick, { note: 79, loud: 0.36, pan, wet: 0.4 });
    this.strike(this.kit.bell, { note: 84, loud: 0.1, pan, wet: 0.6, late: 0.03 });
  }

  launch(pan: number): void {
    for (const [order, note] of [72, 76, 79, 84, 91].entries())
      this.strike(this.kit.bell, { note, loud: 0.125, pan: pan * 0.6, wet: 0.7, late: 0.05 + order * 0.065 });
  }

  turn(on: boolean): void {
    for (const [order, note] of (on ? [76, 84] : [84, 76]).entries())
      this.strike(this.kit.bell, { note, loud: 0.13, wet: 0.4, late: order * 0.09 });
  }

  detent(index: number, speed: number): void {
    const now = this.context.currentTime;
    if (now - this.lastStep < 0.05) return;
    this.lastStep = now;
    const loud = 0.24 / (1 + speed * 0.7);
    this.strike(this.kit.drop, { note: step(index % 10, 67), loud, pan: Math.sin(index) * 0.35, wet: 0.45 });
  }

  card(index: number): void {
    this.strike(this.kit.tick, { note: step(index % 12, 79), loud: 0.42, pan: 0.25, wet: 0.4 });
    this.strike(this.kit.thump, { note: 48, loud: 0.3, pan: 0.25 });
  }

  chapter(index: number): void {
    const chord = ARRIVALS[index] ?? [];
    const last = index === ARRIVALS.length - 1;
    this.strike(this.kit.thump, { note: last ? 31 : 36, loud: last ? 0.42 : 0.38, wet: 0.25 });
    for (const [order, note] of chord.entries())
      this.strike(this.kit.bell, {
        note,
        loud: last ? 0.11 : 0.14,
        pan: (order / (chord.length - 1) - 0.5) * 1.1,
        wet: 0.9,
        late: 0.03 + order * (last ? 0.085 : 0.05),
      });
  }

  letter(index: number, pan: number): void {
    this.strike(this.kit.bell, { note: LETTERS[index] ?? 72, loud: 0.2, pan, wet: 0.8 });
  }

  logo(index: number, pan: number): void {
    this.strike(this.kit.drop, { note: step(index, 72), loud: 0.3, pan, wet: 0.6 });
    this.strike(this.kit.bell, { note: step(index, 72), loud: 0.15, pan, wet: 0.8, late: 0.04 });
  }

  rub(speed: number, chapter: number): void {
    const now = this.context.currentTime;
    const note = [0, 0, -3, -5, 0, 4, -7][chapter] ?? 0;
    this.rubbed.gain.setTargetAtTime(Math.min(speed, 1) * 0.05, now, speed > 0 ? 0.12 : 0.45);
    this.rubbing.playbackRate.setTargetAtTime(2 ** (note / 12) * (1 + speed * 0.006), now, 0.2);
  }

  flow(speed: number): void {
    const now = this.context.currentTime;
    const force = Math.min(speed, 1);
    this.stream.gain.setTargetAtTime(force * 0.2, now, force > 0.02 ? 0.07 : 0.2);
    this.bend.frequency.setTargetAtTime(190 + force * 620, now, 0.1);
  }

  private loop(buffer: AudioBuffer): AudioBufferSourceNode {
    const source = this.context.createBufferSource();
    source.buffer = buffer;
    source.loop = true;
    source.start();
    return source;
  }

  private strike(tone: Tone, { note, loud, pan = 0, wet = 0, late = 0 }: Hit): void {
    if (this.alive > 26) return;
    const { context } = this;
    const source = context.createBufferSource();
    const gain = context.createGain();
    const side = context.createStereoPanner();
    source.buffer = tone.buffer;
    source.playbackRate.value = 2 ** ((note - tone.note + (Math.random() - 0.5) * 0.12) / 12);
    gain.gain.value = loud * (0.9 + Math.random() * 0.2);
    side.pan.value = Math.min(Math.max(pan, -0.8), 0.8);
    source.connect(gain).connect(side).connect(this.bus);
    if (wet > 0) {
      const spill = context.createGain();
      spill.gain.value = wet;
      side.connect(spill).connect(this.send);
    }
    this.alive += 1;
    source.onended = () => {
      this.alive -= 1;
      side.disconnect();
    };
    source.start(context.currentTime + late);
  }
}

export type SoundState = "waiting" | "on" | "off";

export class Sounds {
  private context: AudioContext | undefined;
  private made: Promise<Voices> | undefined;
  private ready: Voices | undefined;
  private greeted = false;
  private wanted = true;
  private woke = -9999;

  constructor(private readonly changed: (state: SoundState) => void) {
    try {
      this.wanted = localStorage.getItem(MEMORY) !== "off";
    } catch {
      this.wanted = true;
    }
    for (const kind of ["pointerdown", "pointerup", "keydown"])
      addEventListener(kind, () => void this.wake(), { passive: true, capture: true });
    document.addEventListener("visibilitychange", () => {
      if (document.hidden) void this.context?.suspend();
      else if (this.wanted) void this.context?.resume();
    });
    this.tell();
  }

  get voices(): Voices | undefined {
    return this.wanted && this.context?.state === "running" ? this.ready : undefined;
  }

  async prepare(): Promise<void> {
    await navigator.mediaDevices?.enumerateDevices().catch(() => []);
    await this.assemble();
    if (this.context?.state === "running") this.greeted = true;
    this.tell();
  }

  toggle(): void {
    if (performance.now() - this.woke < 700) return;
    this.wanted = !this.wanted;
    try {
      localStorage.setItem(MEMORY, this.wanted ? "on" : "off");
    } catch {
      this.woke = -9999;
    }
    if (this.wanted) {
      this.ready?.volume(1);
      if (this.greeted) this.voices?.turn(true);
      else void this.wake();
    } else {
      this.ready?.turn(false);
      this.ready?.volume(0, 0.12);
    }
    this.tell();
  }

  private open(): AudioContext {
    this.context ??= new AudioContext({ latencyHint: "interactive" });
    return this.context;
  }

  private assemble(): Promise<Voices> {
    this.made ??= buildKit().then((kit) => {
      this.ready = new Voices(this.open(), kit);
      return this.ready;
    });
    return this.made;
  }

  private async wake(): Promise<void> {
    if (!this.wanted || this.greeted) return;
    this.woke = performance.now();
    const context = this.open();
    const running = context.resume();
    const voices = await this.assemble();
    await running;
    if (this.greeted) return;
    this.greeted = true;
    voices.turn(true);
    this.tell();
  }

  private tell(): void {
    this.changed(!this.wanted ? "off" : this.context?.state === "running" ? "on" : "waiting");
  }
}
