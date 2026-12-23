import classicSource from "@shared/edge/classic.glsl?raw";
import type { BeatFrame, EdgePlace, EdgeSettings, EdgeStyle, Palette } from "@shared/contract";
import { Mesh, Program, Renderer, Transform, Triangle } from "ogl";
import { hexToRgb01 } from "@/lib/color";
import { frameIntervalMs, laterFrame, takeFrame } from "@/lib/perf/frameCap";
import { settingsState } from "@/lib/stores/settings.svelte";
import { artworkPair, hexToHsb } from "./edgeColors";
import { EdgeMotion, type MotionTuning } from "./edgeMotion";
import { edgeCommon, isSceneLook, sceneDrops, sceneFragment, sceneReach } from "./edgeScenes";
import { sparkFragment, sparkGeometry, sparkSlots, sparkVertex } from "./edgeSparks";

const vertex = `#version 300 es
in vec2 position;
in vec2 uv;
out vec2 vUv;
void main() {
  vUv = uv;
  gl_Position = vec4(position, 0.0, 1.0);
}
`;

const fragment = `#version 300 es
precision highp float;
precision highp int;
out vec4 outColor;
uniform float uStyle;
uniform float uBass;
uniform float uMid;
uniform float uHigh;
${edgeCommon}
${classicSource}
void main() {
  size = uResolution / uScale;
  thick = uThickness / uScale;
  band = uBand;
  outColor = classicFragment();
}
`;

const PLACES: Record<EdgePlace, number> = { all: 0, bottom: 1, top: 2, corners: 3 };

const STYLES: Partial<Record<EdgeStyle, number>> = {
  neon: 0,
  aura: 1,
  line: 2,
  pulse: 3,
  comet: 4,
  equalizer: 5,
  rainbow: 6,
  corners: 7,
  "double-neon": 8,
  ticker: 2,
};

const CLASSIC_REACH: Partial<Record<EdgeStyle, number>> = {
  aura: 3,
  line: 1,
  pulse: 3.4,
  equalizer: 3,
  "double-neon": 1.4,
  ticker: 1,
};

export class EdgeLight {
  readonly canvas: HTMLCanvasElement;
  private renderer: Renderer;
  private program: Program;
  private programs = new Map<string, Program>();
  private uniforms: Record<string, { value: number | number[] }>;
  private root = new Transform();
  private mesh: Mesh;
  private sparks: Mesh;
  private slots = 0;
  private motion = new EdgeMotion();
  private lastStep = 0;
  private capDue = 0;
  private isWoken = false;
  private cancel = () => {};
  private scale = 1;
  private width = 0;
  private height = 0;
  private settings: EdgeSettings | null = null;
  private zoom = 1;
  private peaks = { bass: 0.2, mid: 0.08, high: 0.04 };
  private beatSource: () => BeatFrame;
  private isPlaying = false;

  constructor(beatSource: () => BeatFrame) {
    this.beatSource = beatSource;
    this.renderer = new Renderer({ alpha: true, premultipliedAlpha: true, antialias: false, dpr: 1 });
    this.canvas = this.renderer.gl.canvas as HTMLCanvasElement;
    this.renderer.gl.clearColor(0, 0, 0, 0);
    this.uniforms = {
      uResolution: { value: [1, 1] },
      uTime: { value: 0 },
      uIntensity: { value: 0 },
      uThickness: { value: 24 },
      uGlow: { value: 0.7 },
      uStyle: { value: 0 },
      uBass: { value: 0 },
      uMid: { value: 0 },
      uHigh: { value: 0 },
      uPlace: { value: 0 },
      uScale: { value: 1 },
      uColorA: { value: [0.48, 0.36, 1] },
      uColorB: { value: [1, 0.48, 0.85] },
      uDrift: { value: 0 },
      uBeat: { value: 0 },
      uPulse: { value: 1 },
      uSwell: { value: 1 },
      uHeadA: { value: 0 },
      uHeadB: { value: 0.5 },
      uSpan: { value: 0.72 },
      uTaper: { value: 0.6 },
      uWiggle: { value: 0 },
      uLook: { value: 0 },
      uBand: { value: 80 },
      uSparkle: { value: 0 },
      uDrops: { value: [-1, -1, -1, -1] },
      uDropAt: { value: [0, 0, 0, 0] },
      uStill: { value: 0 },
    };
    this.program = this.build(fragment);
    this.programs.set("classic", this.program);
    const gl = this.renderer.gl;
    this.mesh = new Mesh(gl, { geometry: new Triangle(gl), program: this.program });
    const sparkProgram = new Program(gl, {
      vertex: sparkVertex,
      fragment: sparkFragment,
      transparent: true,
      depthTest: false,
      cullFace: false,
      uniforms: this.uniforms,
    });
    sparkProgram.setBlendFunc(gl.ONE, gl.ONE);
    this.sparks = new Mesh(gl, { geometry: sparkGeometry(gl, 2), program: sparkProgram, renderOrder: 1 });
    this.sparks.visible = false;
    this.mesh.setParent(this.root);
    this.sparks.setParent(this.root);
  }

  private build(source: string): Program {
    return new Program(this.renderer.gl, {
      vertex,
      fragment: source,
      transparent: true,
      depthTest: false,
      uniforms: this.uniforms,
    });
  }

  private use(style: EdgeStyle): void {
    const isScene = isSceneLook(style);
    const isStill = isScene && this.settings?.motion === "still";
    const shown: EdgeStyle = isStill ? "snake" : style;
    const key = isSceneLook(shown) ? shown : "classic";
    let program = this.programs.get(key);
    if (!program) {
      program = this.build(isSceneLook(shown) ? sceneFragment(shown) : fragment);
      this.programs.set(key, program);
    }
    this.program = program;
    this.mesh.program = program;
    this.uniforms.uLook!.value = shown === "twin" ? 1 : 0;
  }

  resize(width: number, height: number): void {
    this.width = width;
    this.height = height;
    const w = Math.max(2, Math.round(width * this.scale));
    const h = Math.max(2, Math.round(height * this.scale));
    this.renderer.setSize(w, h);
    this.uniforms.uScale!.value = this.scale * this.zoom;
    this.canvas.style.width = "100%";
    this.canvas.style.height = "100%";
    this.uniforms.uResolution!.value = [w, h];
    this.uniforms.uThickness!.value = (this.settings?.thickness ?? 24) * this.scale * this.zoom;
    const slots = sparkSlots(width / this.zoom, height / this.zoom);
    if (slots !== this.slots) {
      this.slots = slots;
      this.sparks.geometry.remove();
      this.sparks.geometry = sparkGeometry(this.renderer.gl, slots);
    }
    this.wake();
  }

  setZoom(zoom: number): void {
    this.zoom = zoom;
    if (this.width > 0) this.resize(this.width, this.height);
  }

  setScale(scale: number): void {
    if (scale === this.scale) return;
    this.scale = scale;
    if (this.width > 0) this.resize(this.width, this.height);
  }

  setPalette(palette: Palette): void {
    const uniforms = this.uniforms;
    const isCustom = this.settings?.colorMode === "custom";
    const colors = isCustom ? (this.settings?.customColors ?? []) : [];
    const first = colors[0] ?? palette.primary;
    const second = colors[1] ?? palette.accent;
    uniforms.uColorA!.value = hexToRgb01(first);
    uniforms.uColorB!.value = hexToRgb01(second);
    const [lightA, lightB] = isCustom ? [hexToHsb(first), hexToHsb(second)] : artworkPair(first, second);
    const isTwoColors = this.settings?.twoColors ?? true;
    this.motion.setColors(lightA, isTwoColors ? lightB : lightA, !isCustom);
    this.wake();
  }

  setSettings(settings: EdgeSettings): void {
    this.settings = settings;
    this.uniforms.uThickness!.value = settings.thickness * this.scale * this.zoom;
    this.uniforms.uGlow!.value = settings.glow;
    this.uniforms.uStyle!.value = STYLES[settings.style] ?? 0;
    this.uniforms.uPlace!.value = PLACES[settings.place ?? "all"] ?? 0;
    this.motion.setEnabled(settings.enabled, performance.now() / 1000);
    this.use(settings.style);
    this.wake();
  }

  setPlaying(isPlaying: boolean): void {
    this.isPlaying = isPlaying;
    this.wake();
  }

  wake(): void {
    this.isWoken = true;
    this.later(0);
  }

  destroy(): void {
    this.cancel();
    this.cancel = () => {};
  }

  private later(waitMs: number): void {
    this.cancel();
    this.cancel = laterFrame(waitMs, (time) => this.tick(time));
  }

  private level(value: number, key: "bass" | "mid" | "high", delta: number, floor: number): number {
    const peak = Math.max(value, this.peaks[key] * Math.exp(-delta * 1.1), floor);
    this.peaks[key] = peak;
    return Math.min(1, value / peak);
  }

  private tuning(): MotionTuning {
    const edge = this.settings;
    return {
      motion: edge?.motion ?? "music",
      sensitivity: edge?.sensitivity ?? 0.5,
      reaction: edge?.reaction ?? 0.6,
      smoothness: edge?.smoothness ?? 0.5,
      tailLength: edge?.tailLength ?? 1,
      particles: edge?.particles ?? 0.4,
      thickness: edge?.thickness ?? 24,
    };
  }

  private bands(beat: BeatFrame, seconds: number): void {
    const uniforms = this.uniforms;
    uniforms.uBass!.value = this.level(beat.bass, "bass", seconds, 0.08);
    uniforms.uMid!.value = this.level(beat.mid, "mid", seconds, 0.03);
    uniforms.uHigh!.value = this.level(beat.high, "high", seconds, 0.015);
  }

  private tick(time: number): void {
    const style = this.settings?.style ?? "neon";
    const isScene = isSceneLook(style);
    const now = time / 1000;
    const elapsed = now - this.lastStep;
    const tuning = this.tuning();
    const rate = this.motion.frameRate(this.isPlaying, now, tuning.motion);
    const capped = takeFrame(this.capDue, time, frameIntervalMs(settingsState.current?.performance.fpsCap));
    this.capDue = capped.due;
    if (!this.isWoken && (!capped.draw || (rate > 0 && elapsed < 1 / rate - 0.004))) {
      this.later(Math.max(this.capDue - time, rate > 0 ? 1000 / rate - elapsed * 1000 : 0));
      return;
    }
    this.isWoken = false;
    this.lastStep = now;
    const look = {
      isTwin: style === "twin",
      speed: this.settings?.speed ?? 1,
      reach: isScene ? sceneReach(style) : (CLASSIC_REACH[style] ?? 1.28),
      drops: isScene && sceneDrops(style),
    };
    const seconds = Math.min(0.1, Math.max(0, elapsed));
    const beat = this.beatSource();
    const motion = this.motion.step(now, seconds, beat, this.isPlaying, look, tuning);
    if (!isScene) this.bands(beat, seconds);
    const uniforms = this.uniforms;
    uniforms.uTime!.value = now % 3600;
    uniforms.uIntensity!.value = style === "ticker" ? motion.presence * 0.47 : motion.presence;
    uniforms.uPulse!.value = motion.pulse;
    uniforms.uSwell!.value = motion.swell;
    uniforms.uWiggle!.value = motion.wiggle;
    uniforms.uHeadA!.value = motion.headA;
    uniforms.uHeadB!.value = motion.headB;
    uniforms.uSpan!.value = motion.span;
    uniforms.uTaper!.value = motion.taper;
    uniforms.uDrift!.value = motion.drift;
    uniforms.uBeat!.value = motion.beat;
    uniforms.uSparkle!.value = motion.sparkle;
    uniforms.uBand!.value = motion.band;
    uniforms.uDrops!.value = motion.drops;
    uniforms.uDropAt!.value = motion.dropAt;
    uniforms.uColorA!.value = motion.colorA;
    uniforms.uColorB!.value = motion.colorB;
    uniforms.uStill!.value = motion.isStill ? 1 : 0;
    this.sparks.visible = motion.sparkle > 0;
    this.renderer.render({ scene: this.root });
    const next = this.motion.frameRate(this.isPlaying, now, tuning.motion);
    if (next > 0) this.later(Math.max(this.capDue - time, 1000 / next));
  }
}
