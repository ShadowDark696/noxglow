const BPM = 84;
const STEP = 60 / BPM / 4;
const VOLUME = matchMedia("(pointer: coarse)").matches ? 0.6 : 0.36;
const CHORDS = [
  [57, 64, 67, 71, 72],
  [53, 60, 64, 67, 72],
  [48, 55, 64, 67, 74],
  [55, 62, 66, 69, 74],
  [50, 57, 65, 69, 72],
  [52, 59, 62, 67, 71],
  [53, 60, 64, 69, 72],
  [55, 62, 64, 69, 72],
];
const MELODIES = [
  [4, -1, 2, -1, 3, -1, -1, 1, 4, -1, 3, 2, -1, 1, -1, 2],
  [-1, -1, 3, -1, -1, 4, -1, -1, 2, -1, -1, 1, -1, -1, 3, -1],
  [2, -1, -1, 3, -1, -1, 4, -1, -1, -1, 3, -1, 1, -1, -1, -1],
  [-1, 1, 2, -1, 4, -1, -1, 3, -1, 2, -1, -1, 4, -1, 1, -1],
];

export interface Pulse {
  beat: number;
  level: number;
}

export interface Player {
  play(context: AudioContext): void;
  pause(): void;
  read(time: number, still: boolean): Pulse;
}

function pitch(note: number): number {
  return 440 * 2 ** ((note - 69) / 12);
}

function room(context: AudioContext): AudioBuffer {
  const length = Math.floor(context.sampleRate * 2.8);
  const buffer = context.createBuffer(2, length, context.sampleRate);
  for (let channel = 0; channel < 2; channel++) {
    const data = buffer.getChannelData(channel);
    for (let i = 0; i < length; i++) data[i] = (Math.random() * 2 - 1) * (1 - i / length) ** 3.2;
  }
  return buffer;
}

function crackle(context: AudioContext): AudioBuffer {
  const buffer = context.createBuffer(1, context.sampleRate, context.sampleRate);
  const data = buffer.getChannelData(0);
  for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
  return buffer;
}

class Band {
  readonly analyser: AnalyserNode;
  private readonly master: GainNode;
  private readonly pads: GainNode;
  private readonly output: GainNode;
  private readonly echo: DelayNode;
  private readonly hiss: AudioBuffer;
  private step = 0;
  private next = 0;
  private timer = 0;

  constructor(private readonly context: AudioContext) {
    this.analyser = context.createAnalyser();
    this.master = context.createGain();
    this.pads = context.createGain();
    this.output = context.createGain();
    this.echo = context.createDelay(1.5);
    this.hiss = crackle(context);
    const squeeze = context.createDynamicsCompressor();
    const space = context.createConvolver();
    const wet = context.createGain();
    const back = context.createGain();
    const spill = context.createGain();
    space.buffer = room(context);
    wet.gain.value = 0.42;
    back.gain.value = 0.42;
    spill.gain.value = 0.4;
    this.master.gain.value = 0.62;
    this.output.gain.value = 0;
    this.analyser.fftSize = 512;
    this.analyser.smoothingTimeConstant = 0.55;
    this.echo.delayTime.value = STEP * 3;
    this.echo.connect(back).connect(this.echo);
    this.echo.connect(spill).connect(this.master);
    this.pads.connect(this.master);
    this.pads.connect(space);
    this.echo.connect(space);
    space.connect(wet).connect(this.master);
    this.master.connect(squeeze).connect(this.analyser).connect(this.output).connect(context.destination);
  }

  start(): void {
    const now = this.context.currentTime;
    this.next = now + 0.06;
    this.output.gain.cancelScheduledValues(now);
    this.output.gain.setTargetAtTime(VOLUME, now, 0.8);
    this.timer = window.setInterval(() => this.fill(), 60);
    this.fill();
  }

  stop(): void {
    const now = this.context.currentTime;
    window.clearInterval(this.timer);
    this.output.gain.cancelScheduledValues(now);
    this.output.gain.setTargetAtTime(0, now, 0.18);
  }

  private fill(): void {
    if (this.next < this.context.currentTime) this.next = this.context.currentTime + 0.05;
    while (this.next < this.context.currentTime + 0.25) {
      this.play(this.step, this.next);
      this.step += 1;
      this.next += STEP;
    }
  }

  private play(step: number, at: number): void {
    const bar = Math.floor(step / 16);
    const place = step % 16;
    const verse = bar % 24;
    const resting = verse === 18 || verse === 19;
    const drums = bar > 1 && !resting;
    const chord = CHORDS[bar % CHORDS.length] ?? [];
    const melody = MELODIES[Math.floor(bar / 2) % MELODIES.length] ?? [];
    if (place === 0) this.pad(chord, at);
    if (drums) {
      if (place === 0 || place === 8 || (place === 11 && bar % 2 === 1)) this.kick(at);
      if (place === 4 || place === 12) this.brush(at, 0.16, 1900, 0.17);
      if (place % 2 === 0) this.brush(at, place % 4 === 2 ? 0.05 : 0.025, 8200, 0.045);
    }
    if (bar > 0 && !resting && (place === 0 || place === 6 || place === 10))
      this.bass((chord[0] ?? 48) - 12, at);
    const pick = melody[place] ?? -1;
    if (pick < 0 || Math.random() < 0.15) return;
    const late = Math.random() * 0.012;
    this.pluck((chord[pick] ?? 64) + 12, at + late, 0.045 + 0.03 * (place % 3) + Math.random() * 0.015);
  }

  private pad(chord: number[], at: number): void {
    const { context } = this;
    const filter = context.createBiquadFilter();
    const gain = context.createGain();
    const hold = STEP * 16;
    filter.type = "lowpass";
    filter.frequency.setValueAtTime(380, at);
    filter.frequency.linearRampToValueAtTime(1250, at + hold * 0.6);
    filter.frequency.linearRampToValueAtTime(420, at + hold * 1.15);
    gain.gain.setValueAtTime(0, at);
    gain.gain.linearRampToValueAtTime(0.055, at + 0.7);
    gain.gain.setValueAtTime(0.055, at + hold * 0.9);
    gain.gain.linearRampToValueAtTime(0, at + hold * 1.25);
    filter.connect(gain).connect(this.pads);
    for (const note of chord) {
      for (const drift of [-7, 6]) {
        const voice = context.createOscillator();
        voice.type = "sawtooth";
        voice.frequency.value = pitch(note);
        voice.detune.value = drift;
        voice.connect(filter);
        voice.start(at);
        voice.stop(at + hold * 1.3);
      }
    }
  }

  private kick(at: number): void {
    const { context } = this;
    const voice = context.createOscillator();
    const gain = context.createGain();
    voice.frequency.setValueAtTime(128, at);
    voice.frequency.exponentialRampToValueAtTime(43, at + 0.13);
    gain.gain.setValueAtTime(0.85, at);
    gain.gain.exponentialRampToValueAtTime(0.001, at + 0.42);
    voice.connect(gain).connect(this.master);
    voice.start(at);
    voice.stop(at + 0.45);
    this.pads.gain.setValueAtTime(0.35, at);
    this.pads.gain.linearRampToValueAtTime(1, at + 0.32);
  }

  private bass(note: number, at: number): void {
    const { context } = this;
    const voice = context.createOscillator();
    const gain = context.createGain();
    voice.type = "triangle";
    voice.frequency.value = pitch(note);
    gain.gain.setValueAtTime(0, at);
    gain.gain.linearRampToValueAtTime(0.26, at + 0.02);
    gain.gain.exponentialRampToValueAtTime(0.001, at + 0.5);
    voice.connect(gain).connect(this.master);
    voice.start(at);
    voice.stop(at + 0.55);
  }

  private pluck(note: number, at: number, loud: number): void {
    const { context } = this;
    const voice = context.createOscillator();
    const shine = context.createOscillator();
    const gain = context.createGain();
    voice.type = "sine";
    shine.type = "triangle";
    voice.frequency.value = pitch(note);
    shine.frequency.value = pitch(note + 12);
    gain.gain.setValueAtTime(0, at);
    gain.gain.linearRampToValueAtTime(loud, at + 0.006);
    gain.gain.exponentialRampToValueAtTime(0.0008, at + 0.7);
    voice.connect(gain);
    shine.connect(gain);
    gain.connect(this.master);
    gain.connect(this.echo);
    for (const source of [voice, shine]) {
      source.start(at);
      source.stop(at + 0.75);
    }
  }

  private brush(at: number, loud: number, tone: number, tail: number): void {
    const { context } = this;
    const source = context.createBufferSource();
    const filter = context.createBiquadFilter();
    const gain = context.createGain();
    source.buffer = this.hiss;
    filter.type = "highpass";
    filter.frequency.value = tone;
    gain.gain.setValueAtTime(loud, at);
    gain.gain.exponentialRampToValueAtTime(0.0006, at + tail);
    source.connect(filter).connect(gain).connect(this.master);
    source.start(at, Math.random() * 0.6, tail + 0.05);
  }
}

export function claim(type: string): void {
  const { audioSession } = navigator as Navigator & { audioSession?: { type: string } };
  if (audioSession) audioSession.type = type;
}

function idle(time: number): number {
  const phase = (time * BPM) / 120;
  return Math.exp(-(phase - Math.floor(phase)) * 3.4) * 0.42;
}

export function createPlayer(): Player {
  let band: Band | null = null;
  let playing = false;
  let beat = 0;
  let level = 0;
  let bins = new Uint8Array(0);

  return {
    play(context) {
      if (playing) return;
      band ??= new Band(context);
      playing = true;
      band.start();
    },
    pause() {
      if (!playing) return;
      playing = false;
      band?.stop();
    },
    read(time, still) {
      if (band && playing) {
        if (bins.length === 0) bins = new Uint8Array(band.analyser.frequencyBinCount);
        band.analyser.getByteFrequencyData(bins);
        const low = ((bins[0] ?? 0) + (bins[1] ?? 0)) / 510;
        let sum = 0;
        for (let i = 4; i < 90; i++) sum += bins[i] ?? 0;
        const hit = Math.max(0, (low - 0.52) / 0.48) ** 1.5;
        beat = Math.max(hit, beat * 0.9);
        level += (sum / 86 / 160 - level) * 0.15;
      } else {
        beat = still ? 0.2 : idle(time);
        level += (0.25 - level) * 0.05;
      }
      return { beat: Math.min(beat, 1), level: Math.min(level, 1) };
    },
  };
}
