import { frameIntervalMs, takeFrame } from "@/lib/perf/frameCap";
import { settingsState } from "@/lib/stores/settings.svelte";
import { Mesh, Program, Renderer, Triangle } from "ogl";

export type LyricFxMode = "crt" | "vhs" | "wet-glass";

const MODES: Record<LyricFxMode, number> = { crt: 0, vhs: 1, "wet-glass": 2 };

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
uniform float uTime;
uniform float uMode;
uniform vec2 uResolution;

float hash(vec2 p) {
  return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0)), u.x), u.y);
}

vec4 crt(vec2 uv, vec2 px) {
  float scan = 0.5 + 0.5 * sin(px.y * 3.14159);
  float roll = smoothstep(0.0, 0.08, abs(fract(uv.y - uTime * 0.08) - 0.5) - 0.42);
  vec2 c = uv - 0.5;
  float vignette = smoothstep(0.35, 0.75, length(c * vec2(1.0, 1.3)));
  float flicker = 0.04 * hash(vec2(floor(uTime * 24.0)));
  float dark = (1.0 - scan) * 0.32 + vignette * 0.7 + flicker;
  vec3 glow = vec3(0.24, 1.0, 0.48) * (1.0 - roll) * 0.05;
  return vec4(glow, clamp(dark, 0.0, 0.85));
}

vec4 vhs(vec2 uv, vec2 px) {
  float line = floor(px.y / 2.0);
  float band = smoothstep(0.92, 1.0, sin(uv.y * 6.0 - uTime * 1.7));
  float jitter = hash(vec2(line, floor(uTime * 30.0)));
  float snow = step(0.985 - band * 0.2, hash(px + floor(uTime * 60.0)));
  float tear = band * step(0.6, jitter);
  vec3 tint = mix(vec3(1.0, 0.0, 0.27), vec3(0.0, 0.88, 1.0), step(0.5, jitter));
  float alpha = snow * 0.55 + tear * 0.18 + 0.06 * (1.0 - fract(px.y / 3.0));
  vec3 color = mix(vec3(0.92), tint, tear);
  return vec4(color, clamp(alpha, 0.0, 0.7));
}

vec4 wet(vec2 uv) {
  vec2 p = uv * vec2(uResolution.x / uResolution.y, 1.0) * 7.0;
  vec2 cell = floor(p);
  vec2 f = fract(p) - 0.5;
  float seed = hash(cell);
  float fall = fract(seed * 7.0 + uTime * (0.05 + seed * 0.08));
  vec2 drop = vec2((seed - 0.5) * 0.5, 0.45 - fall * 0.9);
  float size = 0.08 + seed * 0.1;
  float d = length((f - drop) * vec2(1.0, 0.8));
  float body = smoothstep(size, size * 0.6, d);
  float rim = smoothstep(size, size * 0.85, d) - body;
  vec2 light = normalize(vec2(-0.4, 0.6));
  float spec = smoothstep(0.6, 1.0, dot(normalize(f - drop + 1e-4), light)) * body;
  float fog = 0.08 + 0.06 * noise(uv * 6.0 + uTime * 0.03);
  float alpha = fog * (1.0 - body) + rim * 0.35 + spec * 0.6;
  vec3 color = mix(vec3(0.75, 0.82, 0.9), vec3(1.0), spec);
  return vec4(color, clamp(alpha, 0.0, 0.8));
}

void main() {
  vec2 px = vUv * uResolution;
  vec4 color = uMode < 0.5 ? crt(vUv, px) : uMode < 1.5 ? vhs(vUv, px) : wet(vUv);
  outColor = vec4(color.rgb * color.a, color.a);
}
`;

export class LyricFx {
  readonly canvas: HTMLCanvasElement;
  private renderer: Renderer;
  private program: Program;
  private mesh: Mesh;
  private frame = 0;

  constructor(canvas: HTMLCanvasElement, mode: LyricFxMode) {
    this.renderer = new Renderer({ canvas, alpha: true, premultipliedAlpha: true, antialias: false, dpr: 1 });
    this.canvas = this.renderer.gl.canvas as HTMLCanvasElement;
    this.renderer.gl.clearColor(0, 0, 0, 0);
    this.program = new Program(this.renderer.gl, {
      vertex,
      fragment,
      transparent: true,
      depthTest: false,
      uniforms: {
        uTime: { value: 0 },
        uMode: { value: MODES[mode] },
        uResolution: { value: [1, 1] },
      },
    });
    this.mesh = new Mesh(this.renderer.gl, {
      geometry: new Triangle(this.renderer.gl),
      program: this.program,
    });
  }

  setMode(mode: LyricFxMode): void {
    this.program.uniforms.uMode!.value = MODES[mode];
  }

  resize(width: number, height: number): void {
    const w = Math.max(2, Math.round(width));
    const h = Math.max(2, Math.round(height));
    this.renderer.setSize(w, h);
    this.program.uniforms.uResolution!.value = [w, h];
  }

  start(): void {
    if (this.frame) return;
    let due = 0;
    const tick = (time: number) => {
      const frame = takeFrame(due, time, frameIntervalMs(settingsState.current?.performance.fpsCap));
      due = frame.due;
      if (frame.draw) {
        this.program.uniforms.uTime!.value = time / 1000;
        this.renderer.render({ scene: this.mesh });
      }
      this.frame = requestAnimationFrame(tick);
    };
    this.frame = requestAnimationFrame(tick);
  }

  destroy(): void {
    cancelAnimationFrame(this.frame);
    this.frame = 0;
    this.renderer.gl.getExtension("WEBGL_lose_context")?.loseContext();
  }
}
