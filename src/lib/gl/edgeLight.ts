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

vec3 hue(float h) {
  vec3 k = clamp(abs(mod(h * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
  return k * k * (3.0 - 2.0 * k);
}

float tube(float depth, float at, float width) {
  float d = (depth - at) / width;
  return exp(-d * d);
}

void main() {
  size = uResolution / uScale;
  thick = uThickness / uScale;
  band = uBand;
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) {
    outColor = vec4(0.0);
    return;
  }
  float along = place.y / total;
  int style = int(uStyle + 0.5);
  bool isWhole = style == 3 || style == 5 || uStill > 0.5;
  float b = 0.5 - 0.5 * cos(along * 2.0 * PI);
  vec2 lit = isWhole ? vec2(1.0 - b, b) : litBy(along);
  float strength = isWhole ? 1.0 : max(lit.x, lit.y);
  if (strength <= 0.0 && style != 4) {
    outColor = vec4(0.0);
    return;
  }
  float waves = max(round(total / 440.0), 1.0);
  float ripple = isWhole ? 1.0 : 1.0 + 0.28 * sin(along * waves * 2.0 * PI - uWiggle);
  vec3 tint = uColorA * lit.x + uColorB * lit.y;
  float reach = thick * ripple * mix(0.55, 1.0, saturate(strength)) * mix(0.15, 1.0, saturate(uIntensity)) * uSwell;
  float core = exp(-depth / (reach * 0.12));
  float spread = reach * 0.6;
  float halo = exp(-(depth / spread) * (depth / spread));
  float glow = core + halo * uGlow * 0.65;
  float white = (lit.x + lit.y) * core * 0.15;
  if (style == 1) {
    float wide = reach * 2.2;
    glow = exp(-(depth / wide) * (depth / wide)) * (0.55 + 0.45 * uGlow) + core * 0.25;
    white = core * 0.08 * strength;
  } else if (style == 2) {
    float thin = exp(-depth / (reach * 0.08));
    glow = thin * 1.4 + halo * 0.35 * uGlow;
    white = thin * 0.45 * strength;
  } else if (style == 3) {
    float ring = tube(depth, (1.0 - uBeat) * reach * 3.0, reach * 0.22) * uBeat;
    glow = glow * (0.45 + 0.55 * uBass) + ring * 1.2;
    white = core * 0.2 + ring * 0.3;
  } else if (style == 4) {
    float headA = body(along, uHeadA, uSpan * 0.35, uTaper + 0.8);
    float headB = body(along, uHeadB, uSpan * 0.35, uTaper + 0.8);
    float trail = max(headA, headB);
    tint = (uColorA * headA + uColorB * headB) / max(headA + headB, 0.0001);
    glow = (core + halo * uGlow) * trail;
    white = core * trail * 0.4;
  } else if (style == 5) {
    float width = max(thick * 0.7, 6.0);
    float index = floor(place.y / width);
    float local = fract(place.y / width);
    float pick = hash(vec2(index, 0.0), 40u);
    vec3 mixer = pick < 0.33 ? vec3(0.75, 0.2, 0.05) : pick < 0.66 ? vec3(0.2, 0.65, 0.15) : vec3(0.05, 0.3, 0.65);
    float level = saturate(dot(mixer, vec3(uBass, uMid, uHigh)));
    float height = reach * (0.35 + 2.2 * pow(level, 0.8));
    float column = sstep(0.0, 0.08, local) * (1.0 - sstep(0.62, 0.7, local));
    float bar = column * (1.0 - sstep(height - 1.5, height, depth));
    float bend = min(size.x, size.y) * 0.2;
    vec2 bendGap = abs(p - clamp(p, vec2(bend), size - bend));
    bar *= 1.0 - sstep(0.0, 24.0, min(bendGap.x, bendGap.y));
    glow = bar * 0.8 + halo * 0.3 * uGlow;
    white = bar * sstep(height * 0.6, height, depth) * 0.2;
  } else if (style == 6) {
    tint = hue(fract(along + uDrift * 0.03)) * strength;
  } else if (style == 7) {
    float nearest = length(vec2(min(p.x, size.x - p.x), min(p.y, size.y - p.y)));
    float corner = 1.0 - sstep(thick * 3.0, thick * 11.0, nearest);
    glow *= corner;
    white *= corner;
  } else if (style == 8) {
    float outer = exp(-depth / (reach * 0.1));
    float inner = tube(depth, reach * 0.9, reach * 0.1);
    glow = (outer + inner) * 1.2 + halo * 0.3 * uGlow;
    white = (outer + inner) * 0.3 * strength;
  }
  float fade = sstep(band, band * 0.75, depth);
  vec3 rgb = (tint * glow + white) * fade;
  float grain = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453);
  rgb = max(rgb + (grain - 0.5) / 255.0, 0.0);
  rgb *= uPulse * placeMask(p) * pow(saturate(uIntensity), 1.6);
  float peak = max(rgb.r, max(rgb.g, rgb.b));
  rgb *= peak > 0.0 ? (1.0 - exp(-peak * 1.4)) / peak : 0.0;
  outColor = vec4(rgb, saturate(max(rgb.r, max(rgb.g, rgb.b))));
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
