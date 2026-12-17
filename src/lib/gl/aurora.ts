import type { Palette } from "@shared/contract";
import { Mesh, Program, Renderer, Triangle } from "ogl";
import { hexToRgb01 } from "@/lib/color";
import { frameIntervalMs, takeFrame } from "@/lib/perf/frameCap";
import { settingsState } from "@/lib/stores/settings.svelte";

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
uniform float uBeat;
uniform float uAspect;
uniform vec3 uPrimary;
uniform vec3 uSecondary;
uniform vec3 uAccent;
uniform vec3 uDark;

float blob(vec2 p, vec2 center, float size) {
  float d = length((p - center) * vec2(uAspect, 1.0));
  return smoothstep(size, 0.0, d);
}

void main() {
  vec2 p = vUv;
  float t = uTime * 0.12;
  vec2 a = vec2(0.25 + 0.2 * sin(t * 1.3), 0.3 + 0.2 * cos(t * 1.1));
  vec2 b = vec2(0.75 + 0.18 * cos(t * 0.9), 0.35 + 0.22 * sin(t * 1.4));
  vec2 c = vec2(0.5 + 0.25 * sin(t * 0.7 + 2.0), 0.8 + 0.12 * cos(t * 1.2));
  vec3 color = uDark;
  color = mix(color, uPrimary, blob(p, a, 0.75 + uBeat * 0.12) * 0.85);
  color = mix(color, uSecondary, blob(p, b, 0.7) * 0.8);
  color = mix(color, uAccent, blob(p, c, 0.55 + uBeat * 0.1) * 0.6);
  color += uAccent * uBeat * 0.06;
  outColor = vec4(color, 1.0);
}
`;

export class Aurora {
  readonly canvas: HTMLCanvasElement;
  private renderer: Renderer;
  private program: Program;
  private mesh: Mesh;
  private frame = 0;
  private beatLevel = 0;
  private isActive = true;

  constructor() {
    this.renderer = new Renderer({ alpha: false, antialias: false, dpr: 1, preserveDrawingBuffer: true });
    this.canvas = this.renderer.gl.canvas as HTMLCanvasElement;
    this.program = new Program(this.renderer.gl, {
      vertex,
      fragment,
      uniforms: {
        uTime: { value: 0 },
        uBeat: { value: 0 },
        uAspect: { value: 1 },
        uPrimary: { value: [0.48, 0.36, 1] },
        uSecondary: { value: [0.23, 0.18, 0.56] },
        uAccent: { value: [1, 0.48, 0.85] },
        uDark: { value: [0.04, 0.04, 0.08] },
      },
    });
    this.mesh = new Mesh(this.renderer.gl, {
      geometry: new Triangle(this.renderer.gl),
      program: this.program,
    });
  }

  resize(width: number, height: number): void {
    const scale = 0.5;
    this.renderer.setSize(Math.max(2, Math.round(width * scale)), Math.max(2, Math.round(height * scale)));
    this.canvas.style.width = "100%";
    this.canvas.style.height = "100%";
    this.program.uniforms.uAspect!.value = width / Math.max(1, height);
  }

  setPalette(palette: Palette): void {
    const uniforms = this.program.uniforms;
    uniforms.uPrimary!.value = hexToRgb01(palette.primary);
    uniforms.uSecondary!.value = hexToRgb01(palette.secondary);
    uniforms.uAccent!.value = hexToRgb01(palette.accent);
    uniforms.uDark!.value = hexToRgb01(palette.dark);
  }

  setBeat(level: number): void {
    this.beatLevel = level;
  }

  setActive(isActive: boolean): void {
    this.isActive = isActive;
    if (isActive) this.start();
  }

  start(): void {
    if (this.frame) return;
    let due = 0;
    const tick = (time: number) => {
      const frame = takeFrame(due, time, frameIntervalMs(settingsState.current?.performance.fpsCap));
      due = frame.due;
      if (frame.draw) {
        this.program.uniforms.uTime!.value = time / 1000;
        this.program.uniforms.uBeat!.value = this.beatLevel;
        this.renderer.render({ scene: this.mesh });
      }
      this.frame = this.isActive ? requestAnimationFrame(tick) : 0;
    };
    this.frame = requestAnimationFrame(tick);
  }

  destroy(): void {
    this.isActive = false;
    cancelAnimationFrame(this.frame);
    this.frame = 0;
  }
}
