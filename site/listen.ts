import type { Vector2 } from "three";
import { Sounds } from "./sounds";
import type { SoundState } from "./sounds";
import type { Stage } from "./stage";

const NAMES: Record<SoundState, string> = { waiting: "Click for sound", on: "Sound on", off: "Sound off" };
const THINGS = "a, button";
const WORDS = "[data-split] span, .sources span, .count, [data-design]";
const NOTCHES = 16;

function side(x: number): number {
  return (x / innerWidth) * 1.4 - 0.7;
}

export class Listener {
  readonly sounds: Sounds;
  private last = -1;
  private notch = 0;
  private place = 0;
  private card = 0;
  private held = "";
  private rang = "";
  private rangAt = 0;
  private covered = false;
  private readonly before = { x: 0, y: 0 };
  private rubbing = 0;

  constructor(button: HTMLButtonElement | null) {
    const label = button?.querySelector("b");
    this.sounds = new Sounds((state) => {
      if (label) label.textContent = state === "waiting" && innerWidth < 480 ? "Sound" : NAMES[state];
      button?.setAttribute("aria-pressed", String(state === "on"));
    });
    button?.addEventListener("click", () => this.sounds.toggle());
    const things = [...document.querySelectorAll(THINGS)];
    const words = [...document.querySelectorAll(WORDS)];
    document.addEventListener("pointerover", ({ target, relatedTarget, pointerType, clientX }) => {
      if (pointerType !== "mouse" || !(target instanceof Element)) return;
      const from = relatedTarget instanceof Element ? relatedTarget : null;
      const thing = target.closest(THINGS);
      const word = target.closest(WORDS);
      this.covered = Boolean(thing ?? word);
      if (thing && thing !== from?.closest(THINGS))
        this.sounds.voices?.hover(Math.max(things.indexOf(thing), 0), side(clientX));
      else if (!thing && word && word !== from?.closest(WORDS))
        this.sounds.voices?.word(Math.max(words.indexOf(word), 0), side(clientX));
    });
    document.addEventListener("click", ({ target, clientX }) => {
      if (!(target instanceof Element) || target.closest("[data-foley]")) return;
      const thing = target.closest(THINGS);
      if (!thing) return;
      this.sounds.voices?.press(side(clientX));
      if (thing.matches("[data-file]")) this.sounds.voices?.launch(side(clientX));
    });
  }

  follow(stage: Stage, s: number, chapter: number, passed: number, pointer: Vector2): void {
    const notch = Math.floor(s * NOTCHES);
    const speed = this.last < 0 ? 0 : Math.abs(s - this.last) / Math.max(passed, 0.001);
    const moved = Math.hypot(pointer.x - this.before.x, pointer.y - this.before.y) / Math.max(passed, 0.001);
    const held = this.covered ? "" : stage.touch(pointer, s);
    const { voices } = this.sounds;
    const players = s > 2.9 && s < 3.7;
    if (voices && this.last >= 0) {
      voices.flow(speed < 0.01 ? 0 : speed / 1.5);
      if (players && stage.world.front !== this.card) voices.card(stage.world.front);
      else if (!players && notch !== this.notch && speed > 0.03) voices.detent(notch, speed);
      if (chapter !== this.place && speed < 2.2) {
        voices.chapter(chapter);
        this.place = chapter;
      }
      const since = performance.now() - this.rangAt;
      if (held !== this.held && held !== "glass" && held && since > (held === this.rang ? 500 : 60)) {
        this.rang = held;
        this.rangAt = performance.now();
        const [kind, index] = held.split("-");
        if (kind === "letter") voices.letter(Number(index), pointer.x * 0.7);
        if (kind === "logo") voices.logo(Number(index), pointer.x * 0.7);
      }
      const rubbing = held === "glass" ? Math.min(moved / 1.4, 1) : 0;
      if (rubbing > 0.02 || this.rubbing > 0) voices.rub(rubbing > 0.02 ? rubbing : 0, chapter);
      this.rubbing = rubbing > 0.02 ? rubbing : 0;
    } else this.place = chapter;
    this.card = stage.world.front;
    this.notch = notch;
    this.held = held;
    this.last = s;
    this.before.x = pointer.x;
    this.before.y = pointer.y;
  }
}
