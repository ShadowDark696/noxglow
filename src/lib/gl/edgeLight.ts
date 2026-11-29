import type { BeatFrame, EdgePlace, EdgeSettings, EdgeStyle, Palette } from "@shared/contract";
import { Mesh, Program, Renderer, Transform, Triangle } from "ogl";
import { hexToRgb01 } from "@/lib/color";
import { artworkPair, hexToHsb } from "./edgeColors";
import { EdgeMotion, type MotionTuning } from "./edgeMotion";
import { isSceneLook, sceneDrops, sceneFragment, sceneReach, type SceneLook } from "./edgeScenes";
import { sparkFragment, sparkGeometry, sparkSlots, sparkVertex } from "./edgeSparks";

const vertex = /* glsl */ `#version 300 es
in vec2 position;
in vec2 uv;
out vec2 vUv;
void main() {
  vUv = uv;
  gl_Position = vec4(position, 0.0, 1.0);
}
`;

const fragment = /* glsl */ `#version 300 es
precision highp float;
in vec2 vUv;
out vec4 outColor;
uniform vec2 uResolution;
uniform float uTime;
uniform float uIntensity;
uniform float uThickness;
uniform float uGlow;
uniform float uSpark;
uniform float uStyle;
uniform float uBass;
uniform float uMid;
uniform float uHigh;
uniform float uPhase;
uniform vec3 uColorA;
uniform vec3 uColorB;
uniform vec3 uColorC;

float hash(vec2 p) {
  return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

vec3 vivid(vec3 color) {
  float luma = dot(color, vec3(0.299, 0.587, 0.114));
  vec3 punchy = clamp(mix(vec3(luma), color, 2.2), 0.0, 1.0);
  return punchy / max(max(punchy.r, max(punchy.g, punchy.b)), 0.05);
}

vec3 hue(float h) {
  vec3 k = clamp(abs(mod(h * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
  return k * k * (3.0 - 2.0 * k);
}

float tube(float dist, float at, float width) {
  return 1.0 - smoothstep(0.0, width, abs(dist - at));
}

void main() {
  vec2 px = vUv * uResolution;
  vec2 toEdge = min(px, uResolution - px);
  vec2 half_ = uResolution * 0.5;
  float t = max(1.0, uThickness);
  bool square = uStyle > 1.5 && uStyle < 2.5 || uStyle > 4.5 && uStyle < 5.5;
  bool wide = uStyle > 0.5 && uStyle < 1.5 || uStyle > 5.5 && uStyle < 7.5;
  float radius = square ? 0.0 : wide ? t * 2.0 : t * 1.4;
  vec2 q = abs(px - half_) - (half_ - vec2(radius));
  float dist = max(0.0, -(length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - radius));
  float along = toEdge.x < toEdge.y ? px.y : px.x;
  float lane = toEdge.x < toEdge.y ? 1.0 : 0.0;
  float flame = 0.65 + 0.35 * sin(along * 0.045 + uTime * 2.3 + lane * 3.0) * sin(along * 0.013 - uTime * 1.4);
  float around = atan(px.y - half_.y, (px.x - half_.x) * uResolution.y / uResolution.x) / 6.2831 + 0.5;
  float perimeter = (px.x / uResolution.x + px.y / uResolution.y) * 0.5;
  float wave = 0.5 + 0.5 * sin(perimeter * 6.2831 * 1.5 + uTime * 0.6);
  vec3 tint = vivid(mix(mix(uColorA, uColorB, wave), uColorC, 0.5 + 0.5 * sin(perimeter * 9.0 - uTime * 0.4)));
  float soft = exp(-dist / (t * 0.45)) * 1.0 + exp(-dist / (t * 1.3)) * 0.5 * uGlow;
  float light = 0.0;
  float white = 0.0;
  float sparkleReach = t * 1.6;
  if (uStyle < 0.5) {
    float core = tube(dist, 0.0, t * 0.22);
    light = (core * 1.2 + soft) * (0.82 + 0.18 * flame);
    white = core * 0.75 + exp(-dist / (t * 0.5)) * 0.35;
  } else if (uStyle < 1.5) {
    float body = exp(-dist / (t * 0.9)) * flame;
    light = body * 1.2 + exp(-dist / (t * 2.4)) * 0.45 * uGlow;
    white = body * 0.25;
    sparkleReach = t * 4.0;
  } else if (uStyle < 2.5) {
    float core = exp(-dist / (t * 0.45)) * flame;
    light = core * 1.6 + exp(-dist / t) * 0.8 + exp(-dist / (t * 3.2)) * 0.4 * uGlow;
    white = core * 0.7;
    sparkleReach = t * 2.6;
  } else if (uStyle < 3.5) {
    float ring = exp(-abs(dist - (1.0 - uSpark) * t * 7.0) / (t * 0.6)) * uSpark;
    light = soft * (0.45 + uBass * 0.9) + ring * 1.6;
    white = ring * 0.5;
  } else if (uStyle < 4.5) {
    float head = fract(uPhase);
    float dA = fract(head - around);
    float dB = fract(head + 0.5 - around);
    float tailA = exp(-dA * 14.0) * smoothstep(0.0, 0.02, dA);
    float tailB = exp(-dB * 14.0) * smoothstep(0.0, 0.02, dB);
    float trail = max(tailA, tailB);
    light = soft * (0.12 + trail * 1.3);
    white = trail * tube(dist, 0.0, t * 0.4) * 0.8;
    sparkleReach = t * 0.8;
  } else if (uStyle < 5.5) {
    float width = t * 0.9;
    float index = floor(along / width);
    float local = fract(along / width);
    float band = hash(vec2(index, lane));
    vec3 mixer = band < 0.33 ? vec3(0.75, 0.2, 0.05) : band < 0.66 ? vec3(0.2, 0.65, 0.15) : vec3(0.05, 0.3, 0.65);
    float level = dot(mixer, vec3(uBass, uMid, uHigh));
    float jitter = 0.75 + 0.25 * sin(uTime * (5.0 + band * 6.0) + index * 1.7);
    float height = t * (0.7 + 9.0 * clamp(pow(level, 0.6) * jitter + uSpark * 0.2, 0.0, 1.0));
    float bar = step(local, 0.68) * (1.0 - smoothstep(height - 2.0, height, dist));
    light = bar * 1.35 + exp(-dist / (t * 1.6)) * 0.45 * uGlow;
    white = bar * smoothstep(height * 0.5, height, dist) * 0.4;
    sparkleReach = t * 0.6;
  } else if (uStyle < 6.5) {
    tint = hue(around + uTime * 0.04);
    float body = exp(-dist / (t * 0.9)) * (0.8 + 0.2 * flame);
    light = body * 1.2 + exp(-dist / (t * 2.4)) * 0.45 * uGlow;
    white = body * 0.15;
    sparkleReach = t * 3.0;
  } else if (uStyle < 7.5) {
    float reach = max(toEdge.x, toEdge.y);
    float corner = 1.0 - smoothstep(t * 3.0, t * 11.0, reach);
    light = soft * corner * 1.3;
    white = tube(dist, 0.0, t * 0.4) * corner * 0.6;
    sparkleReach = t * 2.0 * corner + 0.01;
  } else {
    float outer = tube(dist, t * 0.2, t * 0.16);
    float inner = tube(dist, t * 1.05, t * 0.16);
    light = (outer + inner) * 1.4 * (0.85 + 0.15 * flame) + exp(-dist / (t * 1.8)) * 0.45 * uGlow;
    white = (outer + inner) * 0.5;
  }
  tint = mix(tint, vec3(1.0), 0.28);
  vec3 hot = mix(tint, vec3(1.0), clamp(white, 0.0, 1.0));
  vec2 inward = lane > 0.5 ? vec2(px.x < half_.x ? 1.0 : -1.0, 0.0) : vec2(0.0, px.y < half_.y ? 1.0 : -1.0);
  vec2 drift = uStyle > 0.5 && uStyle < 1.5 ? vec2(0.0, uTime * 6.0) : -inward * uTime * (10.0 + uBass * 18.0);
  float sparkle = 0.0;
  for (int layer = 0; layer < 2; layer++) {
    float size = layer == 0 ? 15.0 : 9.0;
    vec2 moved = (px + drift * (1.0 + float(layer) * 0.6)) / size;
    vec2 cell = floor(moved);
    vec2 local = fract(moved);
    float seed = hash(cell + lane * 31.0 + float(layer) * 17.0);
    vec2 center = vec2(hash(cell + 3.1), hash(cell + 7.7));
    float point = smoothstep(layer == 0 ? 2.4 : 1.6, 0.0, length(local - center) * size);
    float twinkle = 0.5 + 0.5 * sin(uTime * 3.0 + seed * 50.0);
    sparkle += point * step(layer == 0 ? 0.5 : 0.62, seed) * twinkle;
  }
  sparkle *= exp(-dist / (sparkleReach * 0.9)) * (0.9 + uSpark * 1.2);
  light *= uIntensity;
  float alpha = clamp(light + sparkle * uIntensity, 0.0, 1.0);
  outColor = vec4(hot * light + mix(tint, vec3(1.0), 0.5) * sparkle * uIntensity, alpha);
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

export class EdgeLight {
  readonly canvas: HTMLCanvasElement;
  private renderer: Renderer;
  private program: Program;
  private programs = new Map<string, Program>();
  private uniforms: Record<string, { value: number | number[] }>;
  private eventSlot = 0;
  private lastEvent = -99;
  private clock = 0;
  private root = new Transform();
  private mesh: Mesh;
  private sparks: Mesh;
  private slots = 0;
  private motion = new EdgeMotion();
  private lastStep = 0;
  private isWoken = false;
  private frame = 0;
  private scale = 1;
  private phase = 0;
  private width = 0;
  private height = 0;
  private intensity = 0;
  private spark = 0;
  private target = 0;
  private lastTime = 0;
  private drift = 0;
  private travel = 0;
  private wiggle = 0;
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
      uSpark: { value: 0 },
      uStyle: { value: 0 },
      uBass: { value: 0 },
      uMid: { value: 0 },
      uHigh: { value: 0 },
      uEnergy: { value: 0 },
      uPhase: { value: 0 },
      uPlace: { value: 0 },
      uScale: { value: 1 },
      uShape: { value: 0 },
      uColorA: { value: [0.48, 0.36, 1] },
      uColorB: { value: [1, 0.48, 0.85] },
      uColorC: { value: [0.23, 0.18, 0.56] },
      uEv0: { value: [0, -99, 0, 0] },
      uEv1: { value: [0, -99, 0, 0] },
      uEv2: { value: [0, -99, 0, 0] },
      uEv3: { value: [0, -99, 0, 0] },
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
    const isStill = isSceneLook(style) && this.settings?.motion === "still";
    const shown: EdgeStyle = isStill ? "snake" : style;
    const key = isSceneLook(shown) ? shown : "classic";
    let program = this.programs.get(key);
    if (!program) {
      program = this.build(isSceneLook(shown) ? sceneFragment(shown) : fragment);
      this.programs.set(key, program);
    }
    this.program = program;
    this.mesh.program = program;
    this.uniforms.uShape!.value = 0;
    this.uniforms.uLook!.value = shown === "twin" ? 1 : 0;
    if (!isSceneLook(style)) this.sparks.visible = false;
  }

  private pushEvent(time: number, strength: number): void {
    const slot = `uEv${this.eventSlot}`;
    this.eventSlot = (this.eventSlot + 1) % 4;
    this.uniforms[slot]!.value = [Math.random(), time, Math.random(), Math.min(1, strength)];
    this.lastEvent = time;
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
    const [first, second, third] = [
      colors[0] ?? palette.primary,
      colors[1] ?? palette.accent,
      colors[2] ?? palette.secondary,
    ];
    uniforms.uColorA!.value = hexToRgb01(first);
    uniforms.uColorB!.value = hexToRgb01(second);
    uniforms.uColorC!.value = hexToRgb01(third);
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
    if (this.frame) return;
    this.lastTime = performance.now();
    this.frame = requestAnimationFrame((time) => this.tick(time));
  }

  destroy(): void {
    cancelAnimationFrame(this.frame);
    this.frame = 0;
  }

  private level(value: number, key: "bass" | "mid" | "high", delta: number, floor: number): number {
    const peak = Math.max(value, this.peaks[key] * Math.exp(-delta * 1.1), floor);
    this.peaks[key] = peak;
    return Math.min(1, value / peak);
  }

  private tick(time: number): void {
    const style = this.settings?.style ?? "neon";
    if (isSceneLook(style)) {
      this.tickScene(time, style);
      return;
    }
    this.tickClassic(time, style);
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

  private tickScene(time: number, style: SceneLook): void {
    const now = time / 1000;
    const elapsed = now - this.lastStep;
    const tuning = this.tuning();
    const rate = this.motion.frameRate(this.isPlaying, now, tuning.motion);
    if (!this.isWoken && rate > 0 && elapsed < 1 / rate - 0.004) {
      this.frame = requestAnimationFrame((next) => this.tick(next));
      return;
    }
    this.isWoken = false;
    this.lastStep = now;
    this.lastTime = time;
    const look = {
      isTwin: style === "twin",
      speed: this.settings?.speed ?? 1,
      reach: sceneReach(style),
      drops: sceneDrops(style),
    };
    const seconds = Math.min(0.1, Math.max(0, elapsed));
    const motion = this.motion.step(now, seconds, this.beatSource(), this.isPlaying, look, tuning);
    const uniforms = this.uniforms;
    uniforms.uTime!.value = now % 3600;
    uniforms.uIntensity!.value = motion.presence;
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
    if (this.motion.frameRate(this.isPlaying, now, tuning.motion) === 0) {
      this.frame = 0;
      return;
    }
    this.frame = requestAnimationFrame((next) => this.tick(next));
  }

  private tickClassic(time: number, style: EdgeStyle): void {
    const delta = Math.min(0.1, (time - this.lastTime) / 1000);
    this.lastTime = time;
    this.isWoken = false;
    const isEnabled = this.settings?.enabled ?? true;
    const beat = this.beatSource();
    const bass = this.level(beat.bass, "bass", delta, 0.08);
    const mid = this.level(beat.mid, "mid", delta, 0.03);
    const high = this.level(beat.high, "high", delta, 0.015);
    this.target = isEnabled && this.isPlaying ? 0.8 + bass * 0.35 + beat.energy * 0.12 : 0;
    if (style === "ticker") this.target *= 0.3;
    const rate = this.target > this.intensity ? 14 : 2.2;
    this.intensity += (this.target - this.intensity) * Math.min(1, rate * delta);
    this.spark = beat.onset ? 1 : this.spark * Math.exp(-delta * 6);
    this.phase = (this.phase + delta * (0.06 + beat.energy * 0.3)) % 1;
    const uniforms = this.uniforms;
    uniforms.uBass!.value = bass;
    uniforms.uMid!.value = mid;
    uniforms.uHigh!.value = high;
    uniforms.uPhase!.value = this.phase;
    uniforms.uEnergy!.value = beat.energy;
    const speed = this.settings?.speed ?? 1;
    this.clock += delta * speed;
    const kick = this.spark;
    const reaction = 0.6;
    const pace = delta * speed;
    this.drift = (this.drift + pace * (1 + 1.2 * reaction * kick) * 0.6) % 1000;
    this.travel = (this.travel + (pace / 16) * (1 + 10 * reaction * kick)) % 1;
    this.wiggle = (this.wiggle + pace * 3 * (1 + 1.5 * kick)) % (2 * Math.PI);
    uniforms.uDrift!.value = this.drift;
    uniforms.uBeat!.value = kick;
    uniforms.uPulse!.value =
      1 - 0.4 * reaction + 0.4 * reaction * Math.min(1, beat.energy) + 0.9 * reaction * kick;
    uniforms.uSwell!.value = 1 + 0.25 * reaction * kick;
    uniforms.uHeadA!.value = this.travel;
    uniforms.uHeadB!.value = (this.travel + 0.5) % 1;
    uniforms.uWiggle!.value = this.wiggle;
    if (this.isPlaying && (beat.onset || this.clock - this.lastEvent > 1.3)) {
      if (this.clock - this.lastEvent > 0.18) this.pushEvent(this.clock, beat.onset ? 0.4 + bass : 0.3);
    }
    this.draw();
    const isIdle = this.target === 0 && this.intensity < 0.004;
    if (isIdle) {
      this.intensity = 0;
      this.renderer.gl.clear(this.renderer.gl.COLOR_BUFFER_BIT);
      this.frame = 0;
      return;
    }
    this.frame = requestAnimationFrame((next) => this.tick(next));
  }

  private draw(): void {
    const uniforms = this.uniforms;
    uniforms.uTime!.value = this.clock;
    uniforms.uIntensity!.value = this.intensity;
    uniforms.uSpark!.value = this.spark;
    this.renderer.render({ scene: this.root });
  }
}
