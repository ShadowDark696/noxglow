import { HOVERS, LAUNCHES, LETTERS, LETTER_TONES, LOGOS, PRESSES, SCENES, step } from "./score";
import type { Kind, Note, Scene } from "./score";
import { buildKit, hall } from "./timbres";
import type { Kit, Name } from "./timbres";

export { buildKit };

const BOOST = 1.5;
const MEMORY = "noxglow-sound";
const CONTROLS = "[data-sound], [data-foley]";
const LOUD = matchMedia("(pointer: coarse)").matches ? 2 : 1;

function take<T>(list: readonly T[], index: number): T {
  return list[((index % list.length) + list.length) % list.length]!;
}

export class Voices {
  private readonly bus: GainNode;
  private readonly send: GainNode;
  private readonly rubbed: GainNode;
  private readonly rubbing: AudioBufferSourceNode;
  private readonly stream: GainNode;
  private readonly bend: BiquadFilterNode;
  private readonly visits = new Map<string, number>();
  private scene: Scene = SCENES[0]!;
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
    const clear = context.createBiquadFilter();
    clear.type = "highpass";
    clear.frequency.value = 220;
    this.send.connect(clear).connect(space).connect(this.bus);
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

  move(chapter: number): void {
    this.scene = SCENES[chapter] ?? this.scene;
  }

  hover(kind: Kind, index: number, pan: number): void {
    const shift = kind === "dot" ? step(index, 0) : 0;
    this.phrase(take(HOVERS[kind], kind === "file" ? index : this.visit(kind)), pan, 0.35, shift);
  }

  word(index: number, pan: number): void {
    const { word, tune, root } = this.scene;
    this.strike(word, step(take(tune, index), root), 0.06, pan, 0.4);
  }

  press(kind: Kind, pan: number): void {
    this.phrase(PRESSES[kind], pan, 0.45);
  }

  launch(pan: number): void {
    this.phrase(take(LAUNCHES, this.visit("launch")), pan * 0.6, 0.7);
  }

  turn(on: boolean): void {
    const [first, second] = on ? [67, 72] : [72, 67];
    this.strike("felt", first, 0.12, -0.1, 0.4);
    this.strike("felt", second, 0.12, 0.1, 0.4, 0.1);
  }

  detent(index: number, speed: number): void {
    const now = this.context.currentTime;
    if (now - this.lastStep < 0.085) return;
    this.lastStep = now;
    const [tone, loud] = take(this.scene.beat, index);
    const note = step(take(this.scene.tune, index), this.scene.root);
    this.strike(
      tone,
      tone === "tap" ? 67 : note,
      (loud * 0.65) / (1 + speed * 0.7),
      Math.sin(index) * 0.35,
      0.35,
    );
  }

  card(index: number): void {
    const note = step(take(this.scene.tune, index), this.scene.root);
    this.strike("tap", 64 + (index % 3) * 2, 0.08, 0.3, 0.15);
    this.strike("marimba", note, 0.14, 0.15, 0.35, 0.015);
    if (index % 3 === 2)
      this.strike("kalimba", step(take(this.scene.tune, index) + 2, 60), 0.07, 0.3, 0.5, 0.1);
  }

  chapter(index: number): void {
    this.move(index);
    this.phrase(take(this.scene.arrivals, this.visit(`chapter-${index}`)), 0, 0.6, 0, 0.5);
  }

  letter(index: number, pan: number): void {
    const [tone, loud] = take(LETTER_TONES, Math.floor(this.visit("letter") / LETTERS.length));
    this.strike(tone, (LETTERS[index] ?? 67) + (tone === "glass" ? 12 : 0), loud, pan, 0.8);
  }

  moon(): void {
    const { touch, tune, root } = this.scene;
    const note = step(take(tune, this.visit("moon")), root);
    this.strike(touch, note, 0.12, 0, 0.7);
    this.strike("glass", Math.max(note, 72) + 12, 0.04, 0, 0.8, 0.09);
  }

  enter(pan: number): void {
    const { touch, tune, root } = this.scene;
    this.strike(touch, step(take(tune, this.visit("enter")), root), 0.06, pan, 0.7);
  }

  logo(index: number, pan: number): void {
    this.phrase(take(LOGOS, index), pan, 0.7);
  }

  rub(speed: number): void {
    this.rubbed.gain.setTargetAtTime(
      Math.min(speed, 1) * 0.07,
      this.context.currentTime,
      speed > 0 ? 0.2 : 0.5,
    );
  }

  flow(speed: number): void {
    const now = this.context.currentTime;
    const force = Math.min(speed, 1);
    const [low, reach, loud] = this.scene.flow;
    this.stream.gain.setTargetAtTime(force * 0.08 * loud, now, force > 0.02 ? 0.12 : 0.3);
    this.bend.frequency.setTargetAtTime(low + force * reach, now, 0.15);
  }

  private visit(place: string): number {
    const count = this.visits.get(place) ?? 0;
    this.visits.set(place, count + 1);
    return count;
  }

  private phrase(notes: readonly Note[], pan: number, wet: number, shift = 0, spread = 0): void {
    for (const [order, [tone, note, loud, late]] of notes.entries()) {
      const side = notes.length > 1 ? (order / (notes.length - 1) - 0.5) * 2 * spread : 0;
      this.strike(tone, note + (tone === "tap" || tone === "sub" ? 0 : shift), loud, pan + side, wet, late);
    }
  }

  private loop(buffer: AudioBuffer): AudioBufferSourceNode {
    const source = this.context.createBufferSource();
    source.buffer = buffer;
    source.loop = true;
    source.start();
    return source;
  }

  private strike(name: Name, note: number, loud: number, pan = 0, wet = 0, late = 0): void {
    if (this.alive > 30) return;
    const { context } = this;
    const sample = this.kit.tones[name].reduce((best, each) =>
      Math.abs(each.note - note) < Math.abs(best.note - note) ? each : best,
    );
    const force = loud * (0.88 + Math.random() * 0.24);
    const source = context.createBufferSource();
    const gain = context.createGain();
    const side = context.createStereoPanner();
    const soften = context.createBiquadFilter();
    soften.type = "lowpass";
    soften.frequency.value = Math.min(1600 + force * 34000, 14000);
    soften.Q.value = 0.3;
    source.buffer = sample.buffer;
    source.playbackRate.value = 2 ** ((note - sample.note + (Math.random() - 0.5) * 0.04) / 12);
    gain.gain.value = force * BOOST;
    side.pan.value = Math.min(Math.max(pan, -0.8), 0.8);
    source.connect(soften).connect(gain).connect(side).connect(this.bus);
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

export function recall(key: string): boolean {
  try {
    return localStorage.getItem(key) !== "off";
  } catch {
    return true;
  }
}

export function remember(key: string, on: boolean): void {
  try {
    localStorage.setItem(key, on ? "on" : "off");
  } catch {
    return;
  }
}

export class Sounds {
  private context: AudioContext | undefined;
  private made: Promise<Voices> | undefined;
  private ready: Voices | undefined;
  private greeted = false;
  private wanted = recall(MEMORY);

  constructor(private readonly changed: (state: SoundState, context?: AudioContext) => void) {
    for (const kind of ["pointerdown", "pointerup", "touchend", "click", "keydown"])
      addEventListener(
        kind,
        ({ target }) => {
          if (!(target instanceof Element && target.closest(CONTROLS))) void this.wake();
        },
        { passive: true, capture: true },
      );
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
    if (this.context?.state === "running") {
      this.ready?.volume(LOUD);
      this.greeted = true;
    }
    this.tell();
  }

  toggle(): void {
    this.set(!this.wanted);
  }

  enable(): void {
    if (this.wanted) void this.wake();
    else this.set(true);
  }

  private set(on: boolean): void {
    if (!on) this.voices?.turn(false);
    this.wanted = on;
    remember(MEMORY, on);
    if (on) this.ready?.volume(LOUD);
    else this.ready?.volume(0, 0.12);
    if (on && this.greeted && this.context?.state === "running") this.voices?.turn(true);
    else if (on) void this.wake();
    this.tell();
  }

  private open(): AudioContext {
    if (!this.context) {
      this.context = new AudioContext({ latencyHint: "interactive" });
      this.context.onstatechange = () => this.tell();
    }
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
    if (!this.wanted || (this.greeted && this.context?.state === "running")) return;
    const context = this.open();
    const running = context.resume();
    const voices = await this.assemble();
    await running;
    if (this.greeted || !this.wanted) return;
    this.greeted = true;
    voices.volume(LOUD);
    voices.turn(true);
    this.tell();
  }

  private tell(): void {
    const running = this.context?.state === "running";
    this.changed(!this.wanted ? "off" : running ? "on" : "waiting", this.context);
  }
}
