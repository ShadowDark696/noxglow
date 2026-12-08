const VERTEX = `attribute vec2 position;
void main() {
  gl_Position = vec4(position, 0.0, 1.0);
}`;

const FRAGMENT = `precision highp float;
uniform vec2 uSize;
uniform float uTime;
uniform vec2 uPointer;
uniform float uEnergy;
uniform vec2 uFocus;

float hash(vec2 p) {
  p = fract(p * vec2(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}

float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  float a = hash(i);
  float b = hash(i + vec2(1.0, 0.0));
  float c = hash(i + vec2(0.0, 1.0));
  float d = hash(i + vec2(1.0, 1.0));
  return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

float fbm(vec2 p) {
  float value = 0.0;
  float amplitude = 0.5;
  mat2 turn = mat2(1.6, 1.2, -1.2, 1.6);
  for (int i = 0; i < 5; i++) {
    value += amplitude * noise(p);
    p = turn * p;
    amplitude *= 0.5;
  }
  return value;
}

void main() {
  vec2 p = (gl_FragCoord.xy - 0.5 * uSize) / uSize.y;
  vec2 drift = p + uPointer * 0.035;
  float t = uTime * (0.03 + uEnergy * 0.03);
  vec2 q = vec2(fbm(drift * 1.5 + t), fbm(drift * 1.5 - t + 3.1));
  vec2 r = vec2(
    fbm(drift * 2.1 + q * 1.8 + vec2(1.7, 9.2) + t * 1.3),
    fbm(drift * 2.1 + q * 1.8 + vec2(8.3, 2.8) - t)
  );
  float n = fbm(drift * 1.7 + r * 2.0);

  vec3 night = vec3(0.022, 0.018, 0.055);
  vec3 ember = vec3(1.0, 0.46, 0.16);
  vec3 rose = vec3(0.93, 0.2, 0.55);
  vec3 tide = vec3(0.22, 0.3, 1.0);
  vec3 violet = vec3(0.5, 0.28, 1.0);

  vec3 shade = night;
  shade = mix(shade, tide * 0.5, smoothstep(0.35, 0.85, r.y) * 0.85);
  shade = mix(shade, violet * 0.45, smoothstep(0.5, 0.9, q.y) * 0.6);
  shade = mix(shade, rose * 0.65, smoothstep(0.45, 0.88, n) * 0.75);
  shade = mix(shade, ember * 0.9, smoothstep(0.55, 0.95, n * q.x * 1.7) * 0.75);
  shade *= 0.95 + 0.45 * uEnergy;

  vec2 focus = (uFocus - 0.5) * vec2(uSize.x / uSize.y, 1.0);
  float glow = exp(-length(p - focus) * 3.2);
  shade += mix(ember, rose, 0.5 + 0.5 * sin(uTime * 0.6)) * glow * (0.18 + 0.35 * uEnergy);

  shade *= smoothstep(1.35, 0.2, length(p * vec2(0.85, 1.15)));

  vec2 grid = gl_FragCoord.xy / 26.0;
  vec2 cell = floor(grid);
  float seed = hash(cell);
  vec2 spot = vec2(hash(cell + 1.7), hash(cell + 4.1)) - 0.5;
  float star = step(0.93, seed) * smoothstep(0.09, 0.0, length(fract(grid) - 0.5 - spot * 0.7));
  star *= 0.45 + 0.55 * sin(uTime * (0.8 + seed * 3.0) + seed * 40.0);
  shade += star * vec3(1.0, 0.95, 0.9) * (1.0 - smoothstep(0.2, 0.75, n));

  gl_FragColor = vec4(shade, 1.0);
}`;

export interface Nebula {
  setPointer(x: number, y: number): void;
  setEnergy(value: number): void;
  setFocus(x: number, y: number): void;
  destroy(): void;
}

function compile(gl: WebGLRenderingContext, kind: number, source: string): WebGLShader | null {
  const shader = gl.createShader(kind);
  if (!shader) return null;
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  return gl.getShaderParameter(shader, gl.COMPILE_STATUS) ? shader : null;
}

function link(gl: WebGLRenderingContext): WebGLProgram | null {
  const vertex = compile(gl, gl.VERTEX_SHADER, VERTEX);
  const fragment = compile(gl, gl.FRAGMENT_SHADER, FRAGMENT);
  const program = gl.createProgram();
  if (!vertex || !fragment || !program) return null;
  gl.attachShader(program, vertex);
  gl.attachShader(program, fragment);
  gl.linkProgram(program);
  return gl.getProgramParameter(program, gl.LINK_STATUS) ? program : null;
}

export function startNebula(canvas: HTMLCanvasElement): Nebula | null {
  const gl = canvas.getContext("webgl", { antialias: false, alpha: false });
  if (!gl) return null;
  const program = link(gl);
  if (!program) return null;
  gl.useProgram(program);
  const buffer = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  const position = gl.getAttribLocation(program, "position");
  gl.enableVertexAttribArray(position);
  gl.vertexAttribPointer(position, 2, gl.FLOAT, false, 0, 0);
  const uniform = (name: string) => gl.getUniformLocation(program, name);
  const size = uniform("uSize");
  const time = uniform("uTime");
  const pointer = uniform("uPointer");
  const energy = uniform("uEnergy");
  const focus = uniform("uFocus");

  const target = { x: 0, y: 0, energy: 0 };
  const current = { x: 0, y: 0, energy: 0 };
  const origin = { x: 0.3, y: 0.5 };
  const started = performance.now();
  let frame = 0;

  const resize = () => {
    const scale = Math.min(window.devicePixelRatio || 1, 1.5);
    canvas.width = Math.round(canvas.clientWidth * scale);
    canvas.height = Math.round(canvas.clientHeight * scale);
    gl.viewport(0, 0, canvas.width, canvas.height);
  };
  const observer = new ResizeObserver(resize);
  observer.observe(canvas);
  resize();

  const draw = (now: number) => {
    current.x += (target.x - current.x) * 0.05;
    current.y += (target.y - current.y) * 0.05;
    current.energy += (target.energy - current.energy) * 0.04;
    gl.uniform2f(size, canvas.width, canvas.height);
    gl.uniform1f(time, (now - started) / 1000);
    gl.uniform2f(pointer, current.x, current.y);
    gl.uniform1f(energy, current.energy);
    gl.uniform2f(focus, origin.x, origin.y);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    frame = requestAnimationFrame(draw);
  };
  frame = requestAnimationFrame(draw);

  return {
    setPointer(x, y) {
      target.x = x;
      target.y = y;
    },
    setEnergy(value) {
      target.energy = value;
    },
    setFocus(x, y) {
      origin.x = x;
      origin.y = y;
    },
    destroy() {
      cancelAnimationFrame(frame);
      observer.disconnect();
    },
  };
}
