import { Mesh, Program, Renderer, Texture, Triangle } from "ogl";
import { frameIntervalMs, takeFrame } from "@/lib/perf/frameCap";
import { settingsState } from "@/lib/stores/settings.svelte";
import { mapRadius } from "./glassSurface";

const MAX_PANELS = 12;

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
uniform sampler2D uBackground;
uniform vec2 uResolution;
uniform vec4 uRects[${MAX_PANELS}];
uniform float uRadii[${MAX_PANELS}];
uniform float uTiny[${MAX_PANELS}];
uniform int uCount;
uniform float uScale;
uniform float uChromatic;

float roundedBox(vec2 p, vec2 halfSize, float r) {
  vec2 q = abs(p) - halfSize + r;
  return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

vec3 sampleSoft(vec2 uv) {
  vec2 px = 1.0 / uResolution;
  vec3 sum = vec3(0.0);
  for (int x = -1; x <= 1; x++) {
    for (int y = -1; y <= 1; y++) {
      sum += texture(uBackground, uv + vec2(float(x), float(y)) * px * 1.5).rgb;
    }
  }
  return sum / 9.0;
}

void main() {
  vec2 frag = vec2(vUv.x, 1.0 - vUv.y) * uResolution;
  vec3 color = texture(uBackground, vUv).rgb;
  for (int i = 0; i < ${MAX_PANELS}; i++) {
    if (i >= uCount) break;
    vec4 rect = uRects[i];
    vec2 halfSize = rect.zw * 0.5;
    vec2 p = frag - (rect.xy + halfSize);
    float radius = uRadii[i];
    float d = roundedBox(p, halfSize, radius);
    if (d >= 0.0) continue;
    float edge = max(min(rect.z, rect.w) * 0.07, radius * 0.85);
    float k = clamp(-d / edge, 0.0, 1.0);
    float lens = 1.0 - sqrt(1.0 - (1.0 - k) * (1.0 - k));
    vec2 e = vec2(1.0, 0.0);
    vec2 n = normalize(vec2(
      roundedBox(p + e.xy, halfSize, radius) - roundedBox(p - e.xy, halfSize, radius),
      roundedBox(p + e.yx, halfSize, radius) - roundedBox(p - e.yx, halfSize, radius)
    ));
    float strength = mix(uScale, uScale * 0.18, uTiny[i]);
    vec2 offset = vec2(n.x, -n.y) * lens * strength / uResolution;
    float chroma = uChromatic * (1.0 - uTiny[i]);
    float r = sampleSoft(vUv + offset * (1.0 + 0.0 * chroma)).r;
    float g = sampleSoft(vUv + offset * (1.0 + 0.075 * chroma)).g;
    float b = sampleSoft(vUv + offset * (1.0 + 0.125 * chroma)).b;
    color = vec3(r, g, b);
    float rim = smoothstep(1.5, 0.0, -d) * (0.3 + 0.4 * max(0.0, -n.y));
    color += rim;
  }
  outColor = vec4(color, 1.0);
}
`;

interface PanelEntry {
  element: HTMLElement;
  radius: number;
  isTiny: boolean;
}

export class WebglGlassBackdrop {
  readonly canvas: HTMLCanvasElement;
  private renderer: Renderer;
  private program: Program;
  private mesh: Mesh;
  private texture: Texture;
  private panels = new Set<PanelEntry>();
  private frame = 0;
  private frameHook: (() => void) | null = null;
  private width = 0;
  private height = 0;
  private rects = new Float32Array(MAX_PANELS * 4);
  private radii = new Float32Array(MAX_PANELS);
  private tinyFlags = new Float32Array(MAX_PANELS);

  constructor(
    source: HTMLCanvasElement,
    private distortion: number,
    private isChromatic: boolean,
  ) {
    this.renderer = new Renderer({ alpha: false, antialias: false, dpr: Math.min(devicePixelRatio, 2) });
    this.canvas = this.renderer.gl.canvas as HTMLCanvasElement;
    this.texture = new Texture(this.renderer.gl, { generateMipmaps: false, image: source });
    this.program = new Program(this.renderer.gl, {
      vertex,
      fragment,
      uniforms: {
        uBackground: { value: this.texture },
        uResolution: { value: [1, 1] },
        uRects: { value: this.rects },
        uRadii: { value: this.radii },
        uTiny: { value: this.tinyFlags },
        uCount: { value: 0 },
        uScale: { value: 80 },
        uChromatic: { value: 1 },
      },
    });
    this.mesh = new Mesh(this.renderer.gl, {
      geometry: new Triangle(this.renderer.gl),
      program: this.program,
    });
    this.canvas.style.cssText = "position:fixed;inset:0;width:100%;height:100%;z-index:-1";
  }

  setFrameHook(hook: () => void): void {
    this.frameHook = hook;
  }

  configure(distortion: number, isChromatic: boolean): void {
    this.distortion = distortion;
    this.isChromatic = isChromatic;
  }

  register(element: HTMLElement, radius: number, isTiny: boolean): () => void {
    const entry: PanelEntry = { element, radius, isTiny };
    this.panels.add(entry);
    return () => this.panels.delete(entry);
  }

  start(): void {
    if (this.frame) return;
    let due = 0;
    const tick = (time: number) => {
      const frame = takeFrame(due, time, frameIntervalMs(settingsState.current?.performance.fpsCap));
      due = frame.due;
      if (frame.draw) this.draw();
      this.frame = requestAnimationFrame(tick);
    };
    this.frame = requestAnimationFrame(tick);
  }

  stop(): void {
    cancelAnimationFrame(this.frame);
    this.frame = 0;
  }

  private resize(width: number, height: number): void {
    this.width = width;
    this.height = height;
    this.renderer.setSize(width, height);
    this.canvas.style.width = "100%";
    this.canvas.style.height = "100%";
  }

  private draw(): void {
    const { innerWidth, innerHeight } = window;
    const dpr = this.renderer.dpr;
    if (innerWidth !== this.width || innerHeight !== this.height) this.resize(innerWidth, innerHeight);
    this.frameHook?.();
    this.texture.needsUpdate = true;
    this.fillPanels(dpr);
    const uniforms = this.program.uniforms;
    uniforms.uResolution!.value = [innerWidth * dpr, innerHeight * dpr];
    uniforms.uScale!.value = 80 * dpr * this.distortion;
    uniforms.uChromatic!.value = this.isChromatic ? 1 : 0;
    this.renderer.render({ scene: this.mesh });
  }

  private fillPanels(dpr: number): void {
    let count = 0;
    for (const panel of this.panels) {
      if (count >= MAX_PANELS) break;
      const box = panel.element.getBoundingClientRect();
      if (box.width === 0 || box.height === 0) continue;
      this.rects.set([box.left * dpr, box.top * dpr, box.width * dpr, box.height * dpr], count * 4);
      this.radii[count] = mapRadius(panel.element, panel.radius) * dpr;
      this.tinyFlags[count] = panel.isTiny ? 1 : 0;
      count += 1;
    }
    this.program.uniforms.uCount!.value = count;
  }
}
