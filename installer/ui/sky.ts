export interface Sky {
  moonX: number;
  moonY: number;
  radius: number;
  phase: number;
  heat: number;
  tiltX: number;
  tiltY: number;
  night: number;
  edge: number;
  flash: number;
  swap: number;
  fill: number;
  fillStart: number;
  fillEnd: number;
  crack: number;
}

const VERTEX = `attribute vec2 a;void main(){gl_Position=vec4(a,0.,1.);}`;

const FRAGMENT = `
precision highp float;
uniform vec2 uSize;
uniform float uTime;
uniform float uScale;
uniform vec3 uMoon;
uniform float uPhase;
uniform float uHeat;
uniform vec2 uTilt;
uniform float uNight;
uniform float uEdge;
uniform float uFlash;
uniform float uSwap;
uniform vec3 uFill;
uniform float uCrack;
uniform sampler2D uText;
uniform sampler2D uWall;

const float TAU = 6.2831853;

float hash(vec3 p) {
  p = fract(p * 0.3183099 + 0.1);
  p *= 17.0;
  return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}

float noise(vec3 p) {
  vec3 i = floor(p);
  vec3 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(
      mix(hash(i), hash(i + vec3(1.0, 0.0, 0.0)), f.x),
      mix(hash(i + vec3(0.0, 1.0, 0.0)), hash(i + vec3(1.0, 1.0, 0.0)), f.x),
      f.y
    ),
    mix(
      mix(hash(i + vec3(0.0, 0.0, 1.0)), hash(i + vec3(1.0, 0.0, 1.0)), f.x),
      mix(hash(i + vec3(0.0, 1.0, 1.0)), hash(i + vec3(1.0, 1.0, 1.0)), f.x),
      f.y
    ),
    f.z
  );
}

float cloud(vec3 p) {
  return noise(p) * 0.55 + noise(p * 2.1 + 4.0) * 0.29 + noise(p * 4.3 + 9.0) * 0.16;
}

vec3 ember(float heat) {
  vec3 color = mix(vec3(0.0), vec3(0.3, 0.0, 0.05), smoothstep(0.0, 0.3, heat));
  color = mix(color, vec3(0.95, 0.07, 0.03), smoothstep(0.24, 0.5, heat));
  color = mix(color, vec3(1.0, 0.42, 0.05), smoothstep(0.46, 0.74, heat));
  return mix(color, vec3(1.0, 0.86, 0.5), smoothstep(0.74, 1.0, heat));
}

mat3 turn() {
  float cx = cos(uTilt.y);
  float sx = sin(uTilt.y);
  float cy = cos(uTilt.x);
  float sy = sin(uTilt.x);
  return mat3(cy, 0.0, -sy, 0.0, 1.0, 0.0, sy, 0.0, cy) * mat3(1.0, 0.0, 0.0, 0.0, cx, sx, 0.0, -sx, cx);
}

float smax(float a, float b, float k) {
  float h = max(k - abs(a - b), 0.0) / k;
  return max(a, b) + h * h * k * 0.25;
}

float shape(vec3 q) {
  float away = mix(0.47, 2.15, pow(uPhase, 1.5));
  float bite = mix(0.8, 0.98, uPhase);
  vec2 cut = vec2(0.76, 0.65) * away;
  return smax(length(q) - 1.0, bite - length(q.xy - cut), 0.16);
}

vec3 slope(vec3 q) {
  vec2 e = vec2(0.0025, -0.0025);
  return normalize(
    e.xyy * shape(q + e.xyy) + e.yyx * shape(q + e.yyx) + e.yxy * shape(q + e.yxy) + e.xxx * shape(q + e.xxx)
  );
}

vec3 spectrum(float t) {
  return 0.5 + 0.5 * cos(TAU * (t + vec3(0.0, 0.33, 0.67)));
}

vec3 studio(vec3 d) {
  vec3 light = vec3(0.004, 0.006, 0.016) + vec3(0.02, 0.035, 0.12) * smoothstep(-0.2, 1.0, d.y);
  float panel = smoothstep(0.1, 0.0, abs(dot(d, normalize(vec3(-0.75, 0.62, 0.0))) - 0.72) - 0.1);
  panel *= smoothstep(0.62, 0.3, abs(dot(d, normalize(vec3(0.62, 0.75, 0.1)))));
  light += vec3(1.0, 0.98, 0.95) * panel * smoothstep(-0.1, 0.4, d.z) * 1.5;
  light += vec3(0.35, 0.5, 1.0) * smoothstep(0.93, 1.0, dot(d, normalize(vec3(0.85, -0.25, 0.3)))) * 0.8;
  light += vec3(1.0, 0.4, 0.14) * smoothstep(0.86, 1.0, dot(d, normalize(vec3(-0.2, -0.95, 0.25)))) * 0.5;
  return light;
}

float letters(vec2 px) {
  vec2 rise = vec2(0.0, 46.0 * uScale);
  float before = texture2D(uText, (px - rise * uSwap) / uSize).r * (1.0 - smoothstep(0.0, 0.55, uSwap));
  float after = texture2D(uText, (px + rise * (1.0 - uSwap)) / uSize).g * smoothstep(0.35, 1.0, uSwap);
  return before + after;
}

vec3 ink(vec2 px) {
  float head = mix(uFill.x, uFill.y, uFill.z);
  float soft = 38.0 * uScale;
  float sung = uFill.z >= 1.0 ? 1.0 : 1.0 - smoothstep(head - soft, head + soft * 0.2, px.x);
  float spark = uFill.z >= 1.0 ? 0.0 : exp(-abs(px.x - head) / soft) * step(0.001, uFill.z);
  return mix(vec3(0.13, 0.145, 0.215), vec3(0.93, 0.91, 0.9), sung) + vec3(1.0, 0.36, 0.08) * spark * 0.55;
}

vec3 behind(vec2 px) {
  vec2 uv = clamp(px / uSize, 0.0, 1.0);
  vec3 wall = texture2D(uWall, uv).rgb;
  wall = wall * wall * 0.34;
  return mix(wall, ink(px), letters(px));
}

float loopAt(vec2 px) {
  vec2 q = vec2(px.x, uSize.y - px.y);
  float w = uSize.x;
  float h = uSize.y;
  float d = min(min(q.x, w - q.x), min(q.y, h - q.y));
  float s;
  if (d == q.y) s = q.x - w * 0.5;
  else if (d == w - q.x) s = w * 0.5 + q.y;
  else if (d == h - q.y) s = w * 0.5 + h + (w - q.x);
  else s = w * 1.5 + h + (h - q.y);
  float around = 2.0 * (w + h);
  return fract(s / around + 1.0);
}

vec4 border(vec2 px) {
  float d = min(min(px.x, uSize.x - px.x), min(px.y, uSize.y - px.y)) / uScale;
  if (d > 190.0) return vec4(0.0);
  float s = loopAt(px);
  float around = 2.0 * (uSize.x + uSize.y) / uScale;
  float back = (uEdge - s) * around;
  float full = smoothstep(0.96, 1.0, uEdge);
  float begin = mix(smoothstep(0.0, 420.0, s * around), 1.0, full);
  float on = exp(-max(-back, 0.0) / (5.0 + d * 0.7)) * begin * smoothstep(0.0, 0.03, uEdge);
  on = max(on, max(full, min(uFlash, 1.0)));
  float head = exp(-length(vec2(back, d * 0.8)) / 60.0) * smoothstep(0.0, 0.03, uEdge) * (1.0 - full);
  float wave = noise(vec3(cos(TAU * s) * 11.0, sin(TAU * s) * 11.0, uTime * 0.7));
  float reach = 10.0 + 16.0 * wave + 30.0 * head + 26.0 * uFlash;
  float glow = 1.05 * exp(-d / 2.6) + 0.55 * exp(-d / reach) + 0.12 * exp(-d / 62.0);
  float cool = mix(smoothstep(0.0, 1700.0, back), 0.5 - 0.5 * cos(TAU * (s * 2.0 - uTime * 0.06)), full);
  cool *= 1.0 - min(uFlash, 1.0) * 0.7;
  vec3 tone = mix(vec3(1.0, 0.36, 0.07), vec3(0.75, 0.04, 0.12), smoothstep(0.0, 0.45, cool));
  tone = mix(tone, vec3(0.16, 0.13, 0.85), smoothstep(0.4, 1.0, cool));
  tone = mix(tone, vec3(1.0, 0.86, 0.66), clamp(head * 0.9 + exp(-d / 2.2) * 0.5, 0.0, 1.0));
  float quiet = 0.045 * exp(-d / 3.0) * uNight;
  vec3 light = tone * glow * on * (0.72 + 0.7 * head + 0.6 * uFlash) + vec3(0.4, 0.5, 1.0) * quiet;
  return vec4(light, clamp(max(light.r, max(light.g, light.b)), 0.0, 1.0));
}

vec4 moon(vec2 px) {
  vec2 p = (px - uMoon.xy) / uMoon.z;
  if (dot(p, p) > 1.35) return vec4(0.0);
  mat3 spin = turn();
  vec3 ro = spin * vec3(p * 0.86, 2.4);
  vec3 rd = spin * normalize(vec3(p * 0.09, -1.0));
  float t = 1.0;
  float near = 1.0;
  float closest = 1.0;
  float hit = 0.0;
  for (int i = 0; i < 56; i++) {
    float d = shape(ro + rd * t);
    if (d < near) {
      near = d;
      closest = t;
    }
    if (d < 0.0012) {
      hit = 1.0;
      break;
    }
    t += d * 0.92;
    if (t > 4.2) break;
  }
  float pixel = 1.6 / uMoon.z;
  float cover = hit > 0.5 ? 1.0 : smoothstep(pixel, 0.0, near);
  if (cover <= 0.0) return vec4(0.0);
  if (hit < 0.5) t = closest;

  vec3 at = ro + rd * t;
  vec3 n = slope(at);
  float facing = clamp(-dot(n, rd), 0.0, 1.0);
  vec3 inward = refract(rd, n, 1.0 / 1.42);
  float depth = 0.05;
  for (int i = 0; i < 26; i++) {
    float d = -shape(at + inward * depth);
    if (d < 0.003) break;
    depth += max(d, 0.012);
  }
  vec3 leave = at + inward * depth;
  vec3 wallNormal = slope(leave);
  vec3 outward = refract(inward, -wallNormal, 1.42);
  if (dot(outward, outward) < 0.1) outward = reflect(inward, -wallNormal);

  vec3 fire = vec3(0.0);
  float veil = 0.0;
  float thick = 1.2 * (1.0 - exp(-depth * 1.1));
  for (int i = 0; i < 8; i++) {
    vec3 q = at + inward * depth * (float(i) + 0.5) / 8.0;
    vec3 flow = q * 1.35 + vec3(0.0, -uTime * 0.09, uTime * 0.05);
    float body = cloud(flow + cloud(flow * 1.2 + 7.0) * 1.7);
    float pool = (dot(q, q) - 0.55) * 0.3 - dot(q.xy, vec2(0.76, 0.65)) * 0.62;
    float heat = smoothstep(0.4, 0.94, body + pool * 0.44 + (uHeat - 0.5) * 0.16);
    fire += ember(heat) * heat * thick * 0.37;
    veil += heat * thick * 0.2;
  }
  fire *= mix(0.62, 1.15, uHeat) * (1.0 - uCrack);

  vec3 local = outward * spin;
  vec2 bend = local.xy * uMoon.z * mix(0.95, 2.3, uPhase);
  vec3 seen;
  seen.r = behind(px + bend * 0.9).r;
  seen.g = behind(px + bend).g;
  seen.b = behind(px + bend * 1.12).b;
  vec3 color = seen * exp(-depth * vec3(0.62, 0.58, 0.36)) * (1.0 - clamp(veil, 0.0, 0.92));
  color += fire;

  vec3 bounce = reflect(rd, n) * spin;
  float rim = pow(1.0 - facing, 3.2);
  color += studio(bounce) * (0.2 + 0.8 * rim);
  color += studio(local) * 0.12;
  color += spectrum(facing * 1.9 + n.x * 0.55 + n.y * 0.3 + uTime * 0.015) * pow(1.0 - facing, 2.3) * 0.5;
  color *= mix(1.0, 0.72, uCrack);

  vec2 z = p + 0.05 * vec2(noise(vec3(p * 7.0, 2.0)), noise(vec3(p * 7.0, 8.0)));
  float line = min(abs(z.y + z.x * 0.6 + 0.1), abs(z.y - z.x * 1.7 - 0.62) + step(0.02, z.y + z.x * 0.6 + 0.1) * 0.4);
  color += vec3(0.7, 0.8, 1.0) * smoothstep(0.014, 0.0, line) * uCrack * 0.8;

  float peak = max(color.r, max(color.g, color.b)) + 0.0001;
  color *= (1.0 - exp(-peak * 1.35)) / peak;
  return vec4(color * cover, cover);
}

void main() {
  vec2 px = gl_FragCoord.xy;
  float away = length(px - uMoon.xy) / uMoon.z;
  float veil = uNight * (0.955 - 0.07 * exp(-away * 0.75));
  vec3 color = vec3(0.007, 0.008, 0.028) * veil;
  float alpha = veil;

  float halo = exp(-max(away - 0.8, 0.0) * 1.9) * (0.05 + 0.17 * uHeat + 0.35 * uFlash) * (1.0 - uCrack);
  vec3 warm = mix(vec3(0.2, 0.24, 0.9), vec3(1.0, 0.24, 0.06), 0.35 + 0.65 * uHeat);
  color += warm * halo;
  alpha = max(alpha, halo * 0.8);

  float text = letters(px);
  color = mix(color, ink(px), text);
  alpha = max(alpha, text);

  vec4 ball = moon(px);
  color = color * (1.0 - ball.a) + ball.rgb;
  alpha = alpha * (1.0 - ball.a) + ball.a;

  vec4 lit = border(px) * step(0.001, uNight + uEdge + uFlash);
  color += lit.rgb;
  alpha = max(alpha, lit.a);
  color += (hash(vec3(px, fract(uTime))) - 0.5) / 220.0 * alpha;
  gl_FragColor = vec4(min(color, vec3(alpha)), alpha);
}
`;

export interface Renderer {
  draw(time: number, sky: Sky): void;
  type(before: string, after: string, paint: (ink: CanvasRenderingContext2D, words: string) => void): void;
  wall(image: TexImageSource): void;
  dispose(): void;
}

function compile(gl: WebGLRenderingContext, kind: number, source: string): WebGLShader | null {
  const shader = gl.createShader(kind);
  if (!shader) return null;
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  return gl.getShaderParameter(shader, gl.COMPILE_STATUS) ? shader : null;
}

export function createRenderer(canvas: HTMLCanvasElement, compact: boolean): Renderer | null {
  const context = canvas.getContext("webgl", { alpha: true, premultipliedAlpha: true, antialias: false });
  if (!context) return null;
  const gl = context;
  const vertex = compile(gl, gl.VERTEX_SHADER, VERTEX);
  const fragment = compile(gl, gl.FRAGMENT_SHADER, FRAGMENT);
  const program = gl.createProgram();
  if (!vertex || !fragment || !program) return null;
  gl.attachShader(program, vertex);
  gl.attachShader(program, fragment);
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return null;
  gl.useProgram(program);

  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  const slot = gl.getAttribLocation(program, "a");
  gl.enableVertexAttribArray(slot);
  gl.vertexAttribPointer(slot, 2, gl.FLOAT, false, 0, 0);

  const names = ["uSize", "uTime", "uScale", "uMoon", "uPhase", "uHeat", "uTilt", "uNight", "uEdge"] as const;
  const more = ["uFlash", "uSwap", "uFill", "uCrack", "uText", "uWall"] as const;
  const at = Object.fromEntries(
    [...names, ...more].map((name) => [name, gl.getUniformLocation(program, name)]),
  ) as Record<(typeof names)[number] | (typeof more)[number], WebGLUniformLocation | null>;

  function texture(unit: number): void {
    gl.activeTexture(gl.TEXTURE0 + unit);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texImage2D(
      gl.TEXTURE_2D,
      0,
      gl.RGBA,
      1,
      1,
      0,
      gl.RGBA,
      gl.UNSIGNED_BYTE,
      new Uint8Array([5, 7, 22, 255]),
    );
  }

  gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
  texture(0);
  texture(1);
  gl.uniform1i(at.uText, 0);
  gl.uniform1i(at.uWall, 1);
  gl.activeTexture(gl.TEXTURE0);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));

  const ratio = window.devicePixelRatio || 1;
  const sheet = document.createElement("canvas");
  let quality = compact ? Math.max(1.5, ratio) : Math.min(2, Math.max(1.5, ratio));
  let slow = 0;
  let last = 0;

  function resize(): void {
    canvas.width = Math.max(1, Math.round(window.innerWidth * quality));
    canvas.height = Math.max(1, Math.round(window.innerHeight * quality));
    gl.viewport(0, 0, canvas.width, canvas.height);
  }

  resize();
  window.addEventListener("resize", resize);

  function layer(
    words: string,
    paint: (ink: CanvasRenderingContext2D, words: string) => void,
  ): ImageData | null {
    sheet.width = Math.max(1, Math.round(window.innerWidth * ratio));
    sheet.height = Math.max(1, Math.round(window.innerHeight * ratio));
    const ink = sheet.getContext("2d", { willReadFrequently: true });
    if (!ink) return null;
    ink.scale(ratio, ratio);
    ink.fillStyle = "#fff";
    if (words) paint(ink, words);
    return ink.getImageData(0, 0, sheet.width, sheet.height);
  }

  return {
    type(before, after, paint) {
      const first = layer(before, paint);
      const second = layer(after, paint);
      if (!first || !second) return;
      for (let index = 0; index < first.data.length; index += 4) {
        first.data[index] = first.data[index + 3] ?? 0;
        first.data[index + 1] = second.data[index + 3] ?? 0;
        first.data[index + 2] = 0;
        first.data[index + 3] = 255;
      }
      gl.activeTexture(gl.TEXTURE0);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, first);
    },
    wall(image) {
      gl.activeTexture(gl.TEXTURE1);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image);
    },
    draw(time, sky) {
      const spent = time - last;
      last = time;
      slow = spent > 34 && spent < 400 ? slow + 1 : Math.max(0, slow - 1);
      if (slow > 18 && quality > 0.45) {
        quality *= 0.75;
        slow = 0;
        resize();
      }
      const height = canvas.height;
      gl.uniform2f(at.uSize, canvas.width, height);
      gl.uniform1f(at.uTime, time / 1000);
      gl.uniform1f(at.uScale, quality);
      gl.uniform3f(at.uMoon, sky.moonX * quality, height - sky.moonY * quality, sky.radius * quality);
      gl.uniform1f(at.uPhase, sky.phase);
      gl.uniform1f(at.uHeat, sky.heat);
      gl.uniform2f(at.uTilt, sky.tiltX, sky.tiltY);
      gl.uniform1f(at.uNight, sky.night);
      gl.uniform1f(at.uEdge, sky.edge);
      gl.uniform1f(at.uFlash, sky.flash);
      gl.uniform1f(at.uSwap, sky.swap);
      gl.uniform3f(at.uFill, sky.fillStart * quality, sky.fillEnd * quality, sky.fill);
      gl.uniform1f(at.uCrack, sky.crack);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    },
    dispose() {
      window.removeEventListener("resize", resize);
      gl.getExtension("WEBGL_lose_context")?.loseContext();
    },
  };
}
