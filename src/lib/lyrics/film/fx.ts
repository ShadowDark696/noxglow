import type { FilmFrame } from "./kit";

export interface Layer {
  texture: WebGLTexture;
  width: number;
  height: number;
}

type Uniform = number | number[];

export interface FxKit {
  width: number;
  height: number;
  ratio: number;
  blur: (input: Layer, sigma: number) => Layer;
  pass: (shader: string, inputs: Record<string, Layer>, values?: Record<string, Uniform>) => Layer;
  keep: (name: string, slots: number, number: number, layer: Layer) => void;
  recall: (name: string, number: number) => Layer | undefined;
  upload: (name: string, source: TexImageSource & { width: number; height: number }) => Layer;
}

interface Kept {
  number: number;
  layer: Layer;
  frame: WebGLFramebuffer;
}

export type FilmEffect = (kit: FxKit, input: Layer, frame: FilmFrame) => Layer;

const HEADER = `#version 300 es
precision highp float;
in vec2 v_uv;
out vec4 color;
uniform vec2 u_size;
uniform float u_time;
`;

const VERTEX = `#version 300 es
in vec2 a_pos;
out vec2 v_uv;
void main() {
  v_uv = a_pos * 0.5 + 0.5;
  gl_Position = vec4(a_pos, 0.0, 1.0);
}`;

const BLUR = `uniform sampler2D u_in;
uniform vec2 u_step;
uniform float u_sigma;
uniform int u_taps;
void main() {
  vec4 sum = texture(u_in, v_uv);
  float total = 1.0;
  for (int i = 1; i <= 48; i++) {
    if (i > u_taps) break;
    float x = float(i);
    float w = exp(-0.5 * x * x / (u_sigma * u_sigma));
    sum += (texture(u_in, v_uv + u_step * x) + texture(u_in, v_uv - u_step * x)) * w;
    total += 2.0 * w;
  }
  color = sum / total;
}`;

const COPY = `uniform sampler2D u_in;
void main() {
  color = texture(u_in, v_uv);
}`;

const MOST_TAPS = 48;

export class FilmFx {
  readonly canvas: HTMLCanvasElement;
  private gl: WebGL2RenderingContext;
  private programs = new Map<string, WebGLProgram>();
  private pool: { layer: Layer; frame: WebGLFramebuffer; busy: boolean }[] = [];
  private source: Layer | null = null;
  private kept = new Map<string, { slots: Kept[]; next: number }>();
  private clock = 0;
  private uploads = new Map<string, Layer>();

  constructor() {
    this.canvas = document.createElement("canvas");
    const gl = this.canvas.getContext("webgl2", { premultipliedAlpha: true, alpha: true });
    if (!gl) throw new Error("webgl2");
    this.gl = gl;
    if (!gl.getExtension("EXT_color_buffer_float")) gl.getExtension("EXT_color_buffer_half_float");
    const buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
  }

  private program(body: string): WebGLProgram {
    const known = this.programs.get(body);
    if (known) return known;
    const gl = this.gl;
    const compile = (type: number, text: string) => {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, text);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS))
        throw new Error(gl.getShaderInfoLog(shader) ?? "shader");
      return shader;
    };
    const program = gl.createProgram()!;
    gl.attachShader(program, compile(gl.VERTEX_SHADER, VERTEX));
    gl.attachShader(program, compile(gl.FRAGMENT_SHADER, HEADER + body));
    gl.bindAttribLocation(program, 0, "a_pos");
    gl.linkProgram(program);
    this.programs.set(body, program);
    return program;
  }

  private texture(width: number, height: number): WebGLTexture {
    const gl = this.gl;
    const texture = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, width, height, 0, gl.RGBA, gl.HALF_FLOAT, null);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return texture;
  }

  private target(width: number, height: number): { layer: Layer; frame: WebGLFramebuffer; busy: boolean } {
    const free = this.pool.find(
      (one) => !one.busy && one.layer.width === width && one.layer.height === height,
    );
    if (free) {
      free.busy = true;
      return free;
    }
    const gl = this.gl;
    const texture = this.texture(width, height);
    const frame = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, frame);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
    const entry = { layer: { texture, width, height }, frame, busy: true };
    this.pool.push(entry);
    return entry;
  }

  private draw(
    body: string,
    inputs: Record<string, Layer>,
    values: Record<string, Uniform>,
    into: WebGLFramebuffer | null,
    width: number,
    height: number,
  ): void {
    const gl = this.gl;
    const program = this.program(body);
    gl.useProgram(program);
    gl.bindFramebuffer(gl.FRAMEBUFFER, into);
    gl.viewport(0, 0, width, height);
    gl.disable(gl.BLEND);
    const size = gl.getUniformLocation(program, "u_size");
    if (size) gl.uniform2f(size, width, height);
    const time = gl.getUniformLocation(program, "u_time");
    if (time) gl.uniform1f(time, this.clock);
    let unit = 0;
    for (const [name, layer] of Object.entries(inputs)) {
      gl.activeTexture(gl.TEXTURE0 + unit);
      gl.bindTexture(gl.TEXTURE_2D, layer.texture);
      gl.uniform1i(gl.getUniformLocation(program, name), unit);
      unit++;
    }
    for (const [name, value] of Object.entries(values)) {
      const place = gl.getUniformLocation(program, name) ?? gl.getUniformLocation(program, `${name}[0]`);
      if (!place) continue;
      if (typeof value === "number") {
        if (Number.isInteger(value) && name === "u_taps") gl.uniform1i(place, value);
        else gl.uniform1f(place, value);
      } else if (value.length === 2) gl.uniform2fv(place, value);
      else if (value.length === 3) gl.uniform3fv(place, value);
      else gl.uniform1fv(place, value);
    }
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }

  private store(name: string, slots: number, width: number, height: number) {
    const known = this.kept.get(name);
    if (known && known.slots[0]?.layer.width === width && known.slots[0]?.layer.height === height)
      return known;
    const gl = this.gl;
    const store = {
      next: 0,
      slots: Array.from({ length: slots }, () => {
        const texture = this.texture(width, height);
        const frame = gl.createFramebuffer()!;
        gl.bindFramebuffer(gl.FRAMEBUFFER, frame);
        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
        return { number: -1, layer: { texture, width, height }, frame };
      }),
    };
    this.kept.set(name, store);
    return store;
  }

  run(picture: HTMLCanvasElement, effects: FilmEffect[], frame: FilmFrame): void {
    const gl = this.gl;
    const width = picture.width;
    const height = picture.height;
    if (this.canvas.width !== width || this.canvas.height !== height) {
      this.canvas.width = width;
      this.canvas.height = height;
    }
    if (!this.source || this.source.width !== width || this.source.height !== height) {
      this.source = { texture: this.texture(width, height), width, height };
    }
    gl.bindTexture(gl.TEXTURE_2D, this.source.texture);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, gl.RGBA, gl.HALF_FLOAT, picture);
    for (const entry of this.pool) entry.busy = false;
    this.clock = frame.time;
    const ratio = width / Math.max(frame.width, 1);
    const kit: FxKit = {
      width,
      height,
      ratio,
      blur: (input, sigma) => {
        const px = sigma * ratio;
        if (px < 0.5) return input;
        const stride = Math.max(1, (px * 3) / MOST_TAPS);
        const taps = Math.min(MOST_TAPS, Math.ceil((px * 3) / stride));
        const across = this.target(width, height);
        this.draw(
          BLUR,
          { u_in: input },
          { u_step: [stride / width, 0], u_sigma: px / stride, u_taps: taps },
          across.frame,
          width,
          height,
        );
        const down = this.target(width, height);
        this.draw(
          BLUR,
          { u_in: across.layer },
          { u_step: [0, stride / height], u_sigma: px / stride, u_taps: taps },
          down.frame,
          width,
          height,
        );
        across.busy = false;
        return down.layer;
      },
      pass: (shader, inputs, values = {}) => {
        const out = this.target(width, height);
        this.draw(shader, inputs, values, out.frame, width, height);
        return out.layer;
      },
      keep: (name, slots, number, layer) => {
        const store = this.store(name, slots, width, height);
        if (store.slots.some((slot) => slot.number === number)) return;
        const slot = store.slots[store.next]!;
        store.next = (store.next + 1) % slots;
        slot.number = number;
        this.draw(COPY, { u_in: layer }, {}, slot.frame, width, height);
      },
      upload: (name, image) => {
        let layer = this.uploads.get(name);
        if (!layer || layer.width !== image.width || layer.height !== image.height) {
          layer = {
            texture: this.texture(image.width, image.height),
            width: image.width,
            height: image.height,
          };
          this.uploads.set(name, layer);
        }
        gl.bindTexture(gl.TEXTURE_2D, layer.texture);
        gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
        gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, gl.RGBA, gl.HALF_FLOAT, image);
        return layer;
      },
      recall: (name, number) =>
        this.kept.get(name)?.slots.find((slot) => slot.number === number && slot.layer.width === width)
          ?.layer,
    };
    let layer: Layer = this.source;
    for (const effect of effects) layer = effect(kit, layer, frame);
    this.draw(COPY, { u_in: layer }, {}, null, width, height);
  }
}
