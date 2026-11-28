export type SceneLook =
  | "snake"
  | "twin"
  | "lava"
  | "fireflies"
  | "ripple"
  | "breath"
  | "led"
  | "leaks"
  | "smoke"
  | "fire"
  | "rain"
  | "lightning"
  | "fireworks"
  | "hearts"
  | "bubbles"
  | "stars"
  | "confetti"
  | "notes"
  | "petals"
  | "butterflies"
  | "snow";

export const SCENE_LOOKS: readonly SceneLook[] = [
  "snake",
  "twin",
  "lava",
  "fireflies",
  "ripple",
  "breath",
  "led",
  "leaks",
  "smoke",
  "fire",
  "rain",
  "lightning",
  "fireworks",
  "hearts",
  "bubbles",
  "stars",
  "confetti",
  "notes",
  "petals",
  "butterflies",
  "snow",
];

const FLOATER_SHAPES: Partial<Record<SceneLook, number>> = {
  hearts: 0,
  bubbles: 1,
  stars: 2,
  confetti: 3,
  notes: 4,
  petals: 5,
  butterflies: 6,
  snow: 7,
};

const common = /* glsl */ `#version 300 es
precision highp float;
in vec2 vUv;
out vec4 outColor;
uniform vec2 uResolution;
uniform float uTime;
uniform float uIntensity;
uniform float uThickness;
uniform float uGlow;
uniform float uSpark;
uniform float uBass;
uniform float uMid;
uniform float uHigh;
uniform float uEnergy;
uniform float uPhase;
uniform float uPlace;
uniform float uScale;
uniform vec3 uColorA;
uniform vec3 uColorB;
uniform vec3 uColorC;
uniform vec4 uEv0;
uniform vec4 uEv1;
uniform vec4 uEv2;
uniform vec4 uEv3;

const float TAU = 6.2831853;

vec2 px;
float Z;
float S;
float D;
float L;

float hash(vec2 p) {
  p = fract(p * vec2(443.897, 441.423));
  p += dot(p, p.yx + 19.19);
  return fract((p.x + p.y) * p.x);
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
  float v = 0.0;
  float a = 0.5;
  for (int i = 0; i < 4; i++) {
    v += a * noise(p);
    p = p * 2.03 + 17.1;
    a *= 0.5;
  }
  return v;
}

vec3 vivid(vec3 color) {
  float luma = dot(color, vec3(0.299, 0.587, 0.114));
  vec3 punchy = clamp(mix(vec3(luma), color, 2.0), 0.0, 1.0);
  return punchy / max(max(punchy.r, max(punchy.g, punchy.b)), 0.05);
}

vec3 hue(float h) {
  vec3 k = clamp(abs(mod(h * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
  return k * k * (3.0 - 2.0 * k);
}

float wrap(float x) {
  return x - L * floor(x / L + 0.5);
}

vec3 tint(float s) {
  float k = 0.5 - 0.5 * cos(s / L * TAU);
  vec3 base = mix(uColorA, uColorB, k);
  return vivid(mix(base, uColorC, 0.25 + 0.25 * sin(s / L * TAU * 2.0 - uTime * 0.3)));
}

void locate(int side) {
  px = vUv * uResolution;
  float w = uResolution.x;
  float h = uResolution.y;
  L = 2.0 * (w + h);
  vec4 d = vec4(px.y, w - px.x, h - px.y, px.x);
  vec4 s = vec4(px.x, w + px.y, w + h + (w - px.x), 2.0 * w + h + (h - px.y));
  D = d[side];
  S = s[side];
}

float placeMask() {
  float h = uResolution.y;
  if (uPlace > 0.5 && uPlace < 1.5) return 1.0 - smoothstep(h * 0.25, h * 0.65, px.y);
  if (uPlace > 1.5 && uPlace < 2.5) return smoothstep(h * 0.35, h * 0.75, px.y);
  if (uPlace > 2.5) {
    vec2 near = min(px, uResolution - px);
    return 1.0 - smoothstep(170.0 * uScale, 420.0 * uScale, length(near));
  }
  return 1.0;
}

float fill(float sd) {
  return 1.0 - smoothstep(-0.8, 0.8, sd);
}


float snakeBody(float along, float head) {
  float t = fract(head - along) / 0.3;
  if (t >= 1.0) return 0.0;
  return smoothstep(0.0, 0.12, t) * pow(1.0 - t, 1.6) * 1.2;
}

vec4 rim(bool twin) {
  float along = S / L;
  float speed = 0.05 + uEnergy * 0.05;
  float headA = fract(uTime * speed);
  float a = snakeBody(along, headA);
  float b = twin ? snakeBody(-along, -fract(-uTime * speed + 0.5)) : snakeBody(along, fract(headA + 0.5));
  float strength = max(a, b);
  if (strength <= 0.0) return vec4(0.0);
  float waves = max(floor(L / (440.0 * uScale) + 0.5), 1.0);
  float ripple = 1.0 + 0.28 * sin(along * waves * TAU - uTime * 2.4);
  float reach = uThickness * 1.4 * ripple * mix(0.6, 1.0, clamp(strength, 0.0, 1.0)) * (1.0 + uBass * 0.3);
  float core = exp(-D / (reach * 0.16));
  float halo = exp(-(D / reach) * (D / reach));
  vec3 colorA = vivid(uColorA);
  vec3 colorB = vivid(uColorB);
  vec3 color = (colorA * a + colorB * b) * (core + halo * uGlow) + (a + b) * core * 0.3;
  if (twin) color += (colorA + colorB + 1.0) * min(a, b) * (core + halo) * 0.6;
  float light = clamp(max(a, b) * (core + halo * uGlow), 0.0, 1.0);
  return vec4(color, light);
}

vec4 scene();

void main() {
  Z = uThickness / 24.0;
  vec4 color = vec4(0.0);
  for (int side = 0; side < 4; side++) {
    locate(side);
    vec4 part = scene();
    color = vec4(max(color.rgb, part.rgb), max(color.a, part.a));
  }
  float mask = placeMask() * uIntensity * 1.4;
  float alpha = clamp(color.a * mask, 0.0, 1.0);
  outColor = vec4(color.rgb * mask, alpha);
}
`;

const floaters = /* glsl */ `
uniform float uShape;

mat2 spin(float a) {
  float c = cos(a);
  float s = sin(a);
  return mat2(c, -s, s, c);
}

float circle(vec2 q, float r) {
  return length(q) - r;
}

float box(vec2 q, vec2 b) {
  vec2 d = abs(q) - b;
  return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0);
}

float oval(vec2 q, vec2 r) {
  return (length(q / r) - 1.0) * min(r.x, r.y);
}

float heart(vec2 q, float r) {
  q.y -= r * 0.15;
  float lobes = min(circle(q - vec2(-0.42, 0.28) * r, 0.5 * r), circle(q - vec2(0.42, 0.28) * r, 0.5 * r));
  float tip = box(spin(0.785) * (q + vec2(0.0, 0.18) * r), vec2(0.52 * r));
  return min(lobes, tip);
}

float star(vec2 q, float r) {
  float a = atan(q.x, q.y);
  float k = 0.5 + 0.5 * cos(a * 5.0);
  float edge = r * mix(0.45, 1.0, k * k * k);
  return (length(q) - edge) * 0.7;
}

float note(vec2 q, float r, float pair) {
  float head = oval(spin(-0.45) * (q - vec2(-0.25 * r, -0.55 * r)), vec2(0.42, 0.3) * r);
  float stem = box(q - vec2(0.1 * r, 0.25 * r), vec2(0.06 * r, 0.8 * r));
  float shape = min(head, stem);
  if (pair > 0.5) {
    float head2 = oval(spin(-0.45) * (q - vec2(0.85 * r, -0.35 * r)), vec2(0.42, 0.3) * r);
    float stem2 = box(q - vec2(1.2 * r, 0.45 * r), vec2(0.06 * r, 0.8 * r));
    float beam = box(spin(-0.18) * (q - vec2(0.65 * r, 1.05 * r)), vec2(0.6 * r, 0.12 * r));
    shape = min(shape, min(min(head2, stem2), beam));
  } else {
    float flag = oval(spin(0.6) * (q - vec2(0.35 * r, 0.75 * r)), vec2(0.3, 0.12) * r);
    shape = min(shape, flag);
  }
  return shape;
}

float butterfly(vec2 q, float r, float open) {
  q.x = abs(q.x) / max(0.15, open);
  float upper = oval(spin(-0.5) * (q - vec2(0.5, 0.25) * r), vec2(0.5, 0.36) * r);
  float lower = oval(spin(0.5) * (q - vec2(0.38, -0.32) * r), vec2(0.34, 0.26) * r);
  return min(upper, lower) * max(0.15, open);
}

float shapeSD(int shape, vec2 q, float r, float age, float seed) {
  if (shape == 0) return heart(q, r);
  if (shape == 1) return abs(circle(q, r)) - 1.4 * uScale;
  if (shape == 2) return star(spin(age * 2.0 + seed * 6.0) * q, r);
  if (shape == 3) {
    vec2 t = spin(age * 9.0 + seed * 20.0) * q;
    t.x /= max(0.2, abs(cos(age * 7.0 + seed * 9.0)));
    return box(t, vec2(0.5, 0.28) * r);
  }
  if (shape == 4) return note(q, r * 1.1, step(0.6, seed));
  if (shape == 5) return oval(spin(age * 4.0 + seed * 8.0) * q, vec2(0.85, 0.4) * r);
  if (shape == 6) return butterfly(q, r, abs(sin(uTime * 11.0 + seed * 30.0)));
  return circle(q, r * 0.45);
}

vec3 shapeColor(int shape, float seed, float s) {
  vec3 base = tint(s);
  if (shape == 0) return mix(base, vec3(1.0, 0.3, 0.45), 0.55);
  if (shape == 1) return mix(base, vec3(1.0), 0.45);
  if (shape == 2) return mix(base, vec3(1.0, 0.92, 0.6), 0.6);
  if (shape == 3) return hue(seed + uTime * 0.05);
  if (shape == 5) return mix(base, vec3(1.0, 0.7, 0.8), 0.6);
  if (shape == 7) return vec3(0.95, 0.97, 1.0);
  return base;
}

vec4 scene() {
  int shape = int(uShape + 0.5);
  float cell = 90.0 * uScale;
  float reach = 260.0 * uScale * (1.0 + uBass * 0.4);
  float slow = shape == 7 ? 1.6 : 1.0;
  vec3 color = vec3(0.0);
  float alpha = 0.0;
  float base = floor(S / cell);
  for (int j = -1; j <= 1; j++) {
    float index = base + float(j);
    for (int k = 0; k < 2; k++) {
      float seed = hash(vec2(index, float(k) + 0.5));
      float period = (4.5 + seed * 3.0) * slow;
      float clock = uTime / period + seed + float(k) * 0.5;
      float age = fract(clock);
      float gen = floor(clock);
      float pick = hash(vec2(index * 7.0 + gen, float(k) + 3.0));
      float s0 = (index + 0.15 + 0.7 * pick) * cell + sin(age * 6.0 + seed * 20.0) * 14.0 * uScale;
      float d0 = age * reach * (0.55 + 0.45 * pick);
      float size = (8.0 + 8.0 * hash(vec2(gen, index))) * uScale * (1.0 + uSpark * 0.35);
      vec2 q = vec2(wrap(S - s0), D - d0);
      if (length(q) > size * 3.0) continue;
      float body = fill(shapeSD(shape, q, size, age, seed));
      float glow = exp(-max(0.0, length(q) - size) / (6.0 * uScale)) * 0.35;
      float fade = smoothstep(0.0, 0.12, age) * (1.0 - smoothstep(0.55, 1.0, age));
      vec3 c = shapeColor(shape, seed, s0);
      color += c * (body + glow * uGlow) * fade;
      alpha = max(alpha, (body + glow * uGlow) * fade);
    }
  }
  float line = exp(-D / (3.0 * uScale)) * 0.35;
  color += tint(S) * line;
  alpha = max(alpha, line);
  return vec4(color, alpha);
}
`;

const bodies: Record<Exclude<SceneLook, keyof typeof FLOATER_SHAPES>, string> = {
  snake: /* glsl */ `
vec4 scene() {
  return rim(false);
}
`,
  twin: /* glsl */ `
vec4 scene() {
  return rim(true);
}
`,
  lava: /* glsl */ `
vec4 scene() {
  float field = 0.0;
  for (int i = 0; i < 6; i++) {
    float seed = hash(vec2(float(i), 4.2));
    float dir = mod(float(i), 2.0) < 0.5 ? 1.0 : -1.0;
    float center = L * fract(seed + dir * uTime * (0.006 + seed * 0.01));
    float width = L * (0.035 + 0.03 * seed) * (1.0 + 0.3 * sin(uTime * 0.4 + seed * 9.0));
    float ds = wrap(S - center);
    field += exp(-ds * ds / (width * width));
  }
  float reach = uThickness * (0.6 + 2.2 * smoothstep(0.2, 1.6, field)) * (1.0 + uBass * 0.35);
  float body = 1.0 - smoothstep(reach - 10.0 * uScale, reach, D);
  float glow = exp(-D / (reach * 0.9)) * 0.6;
  float core = exp(-D / (reach * 0.35));
  vec3 c = tint(S + field * 40.0);
  vec3 color = mix(c, vec3(1.0, 0.95, 0.85), core * 0.35) * (body * 0.9 + glow * uGlow);
  return vec4(color, clamp(body * 0.9 + glow * uGlow, 0.0, 1.0));
}
`,
  fireflies: /* glsl */ `
vec4 scene() {
  float size = 30.0 * uScale;
  vec2 g = vec2(S, D) / size;
  vec2 base = floor(g);
  vec3 color = vec3(0.0);
  float alpha = 0.0;
  for (int x = -1; x <= 1; x++) {
    for (int y = -1; y <= 1; y++) {
      vec2 cell = base + vec2(float(x), float(y));
      if (cell.y < 0.0 || cell.y > 5.0) continue;
      float seed = hash(cell);
      if (seed < 0.2) continue;
      vec2 wander = vec2(sin(uTime * (0.3 + seed) + seed * 40.0), cos(uTime * (0.25 + seed * 0.7) + seed * 17.0));
      vec2 at = cell + 0.5 + wander * 0.4;
      float d = length(vec2(wrap((g.x - at.x) * size) / size, g.y - at.y)) * size;
      float twinkle = pow(0.5 + 0.5 * sin(uTime * (1.5 + seed * 2.0) + seed * 60.0), 3.0);
      float lit = clamp(twinkle * 1.8 + uSpark * 0.9, 0.0, 2.0) * (1.0 - cell.y / 6.0);
      float spot = exp(-d * d / (6.0 * uScale * uScale)) + exp(-d / (9.0 * uScale)) * 0.35 * uGlow;
      vec3 c = mix(tint(cell.x * size), vec3(1.0, 0.95, 0.6), 0.4);
      color += c * spot * lit;
      alpha = max(alpha, spot * lit);
    }
  }
  float line = exp(-D / (2.5 * uScale)) * 0.18;
  return vec4(color + tint(S) * line, max(alpha, line));
}
`,
  ripple: /* glsl */ `
float ring(vec4 ev) {
  float age = uTime - ev.y;
  if (age < 0.0 || age > 4.0) return 0.0;
  float ds = abs(wrap(S - ev.x * L));
  float radius = age * 520.0 * uScale;
  float width = (18.0 + age * 30.0) * uScale;
  float r = exp(-pow((ds - radius) / width, 2.0));
  return r * exp(-age * 0.7) * (0.8 + ev.w);
}

vec4 scene() {
  float rings = ring(uEv0) + ring(uEv1) + ring(uEv2) + ring(uEv3);
  float depth = exp(-D / (uThickness * (0.8 + rings * 2.5)));
  float still = exp(-D / (uThickness * 0.6)) * 0.45;
  float light = rings * depth * 2.2 + still;
  vec3 color = mix(tint(S), vec3(1.0), clamp(rings * depth * 0.4, 0.0, 0.6));
  return vec4(color * light, clamp(light, 0.0, 1.0));
}
`,
  breath: /* glsl */ `
vec4 scene() {
  float b = 0.5 - 0.5 * cos(uTime * 0.85);
  b = b * b * (3.0 - 2.0 * b);
  float depth = uThickness * (0.35 + 2.6 * b * (0.7 + uEnergy * 0.6));
  float body = exp(-D / depth);
  float glow = exp(-D / (depth * 2.4)) * 0.4 * uGlow;
  float light = (body * (0.55 + 0.6 * b) + glow);
  vec3 color = tint(S + uTime * 40.0);
  return vec4(color * light, clamp(light, 0.0, 1.0));
}
`,
  led: /* glsl */ `
vec4 scene() {
  float pitch = 15.0 * Z;
  float rowPitch = 10.0 * Z;
  float rows = 7.0;
  float row = floor(D / rowPitch);
  if (row >= rows) return vec4(0.0);
  float index = floor(S / pitch);
  vec2 q = vec2(S - (index + 0.5) * pitch, D - (row + 0.5) * rowPitch);
  vec2 box = abs(q) - vec2(pitch * 0.34, rowPitch * 0.3);
  float sd = length(max(box, 0.0)) + min(max(box.x, box.y), 0.0) - 1.4 * Z;
  float lamp = fill(sd);
  float seed = hash(vec2(index, 3.7));
  vec3 mixer = seed < 0.34 ? vec3(0.8, 0.15, 0.05) : seed < 0.67 ? vec3(0.2, 0.65, 0.15) : vec3(0.05, 0.3, 0.65);
  float level = dot(mixer, vec3(uBass, uMid, uHigh));
  float jitter = 0.55 + 0.45 * sin(uTime * (4.0 + seed * 5.0) + index * 1.3);
  float lit = max(1.0, floor(clamp(level * jitter * 1.2 + uSpark * 0.12, 0.0, 1.0) * rows + 0.5));
  float on = step(row + 0.5, lit);
  float top = on * step(lit - 1.5, row);
  float t = row / (rows - 1.0);
  vec3 c = t < 0.5 ? vivid(uColorA) : t < 0.8 ? vivid(uColorB) : vivid(uColorC);
  float bloom = exp(-max(sd, 0.0) / (2.2 * Z)) * 0.45 * uGlow * on;
  float core = exp(-length(q) / (3.0 * Z)) * on;
  float dim = lamp * 0.035;
  float light = lamp * on * (0.95 + top * 0.25) + bloom + dim;
  vec3 color = mix(c, vec3(1.0), clamp(core * 0.35 + top * 0.3, 0.0, 0.6)) * (lamp * on + bloom) + c * dim;
  return vec4(color, clamp(light, 0.0, 1.0));
}
`,
  leaks: /* glsl */ `
vec4 scene() {
  float light = 0.0;
  vec3 color = vec3(0.0);
  for (int i = 0; i < 4; i++) {
    float seed = hash(vec2(float(i), 9.1));
    float center = L * fract(seed + uTime * (0.004 + seed * 0.006) * (mod(float(i), 2.0) < 0.5 ? 1.0 : -1.0));
    float width = L * (0.07 + 0.06 * seed);
    float swell = 0.5 + 0.5 * sin(uTime * (0.2 + seed * 0.3) + seed * 30.0);
    float ds = wrap(S - center);
    float patch_ = exp(-ds * ds / (width * width)) * swell;
    float depth = 140.0 * uScale * (0.5 + swell) * (1.0 + uBass * 0.3);
    float l = patch_ * exp(-D / depth);
    vec3 warm = mix(tint(center), vec3(1.0, 0.6, 0.28), 0.55 + uSpark * 0.2);
    color += warm * l;
    light += l;
  }
  return vec4(color * 1.2, clamp(light * 1.1, 0.0, 1.0));
}
`,
  smoke: /* glsl */ `
vec4 scene() {
  float y = px.y;
  vec2 p = vec2(px.x, y) / (220.0 * uScale);
  vec2 warp = vec2(fbm(p + vec2(0.0, -uTime * 0.12)), fbm(p + vec2(5.2, -uTime * 0.1)));
  float n = fbm(p * 1.6 + warp * 1.8 - vec2(0.0, uTime * 0.22));
  float rise = exp(-y / (260.0 * uScale * (1.0 + uEnergy * 0.4)));
  float density = smoothstep(0.3, 0.75, n) * rise * 1.5;
  float line = exp(-y / (3.0 * uScale)) * 0.5;
  vec3 color = tint(px.x + n * 300.0);
  float light = density * 0.85 + line;
  return vec4(color * light, clamp(light, 0.0, 1.0));
}
`,
  fire: /* glsl */ `
vec4 scene() {
  float y = px.y;
  float x = px.x;
  float height = (90.0 + 170.0 * fbm(vec2(x * 0.004, uTime * 0.6))) * uScale * (1.0 + uBass * 0.7 + uSpark * 0.3);
  float n = fbm(vec2(x * 0.018, y * 0.014 - uTime * 1.7) / uScale);
  float v = (1.0 - y / height) + (n - 0.5) * 0.7;
  float flame = smoothstep(0.0, 0.35, v);
  float heat = smoothstep(0.45, 1.05, v);
  vec3 c = mix(tint(x), vec3(1.0, 0.78, 0.35), heat * 0.7);
  c = mix(c, vec3(1.0, 0.97, 0.88), smoothstep(0.85, 1.2, v));
  float glow = exp(-y / (height * 1.4)) * 0.3 * uGlow;
  float light = flame + glow;
  return vec4(c * light, clamp(light, 0.0, 1.0));
}
`,
  rain: /* glsl */ `
vec4 scene() {
  float column = 7.0 * uScale;
  float index = floor(px.x / column);
  float light = 0.0;
  for (int k = 0; k < 2; k++) {
    float seed = hash(vec2(index, float(k) + 1.7));
    if (seed < 0.4) continue;
    float speed = (0.6 + seed * 0.7) * (1.0 + uEnergy * 0.4);
    float span = uResolution.y * 1.4;
    float headY = uResolution.y * 1.2 - fract(seed * 13.0 + uTime * speed * 0.5) * span;
    float x = (index + 0.5) * column;
    float len = (40.0 + seed * 50.0) * uScale;
    float dy = px.y - headY;
    float streak = step(0.0, dy) * (1.0 - smoothstep(0.0, len, dy)) * exp(-abs(px.x - x) / (0.8 * uScale));
    light += streak * 0.75;
  }
  float near = exp(-D / (170.0 * uScale));
  float splash = exp(-px.y / (5.0 * uScale)) * (0.4 + 0.6 * noise(vec2(px.x * 0.05, uTime * 4.0)));
  float total = light * near + splash * 0.5;
  vec3 color = mix(tint(S), vec3(0.85, 0.92, 1.0), 0.5);
  return vec4(color * total, clamp(total, 0.0, 1.0));
}
`,
  lightning: /* glsl */ `
float bolt(vec4 ev) {
  float age = uTime - ev.y;
  if (age < 0.0 || age > 0.7) return 0.0;
  float depth = (160.0 + 140.0 * ev.z) * uScale * (0.7 + ev.w * 0.6);
  if (D > depth) return 0.0;
  float k = D / depth;
  float s0 = ev.x * L;
  float path = (fbm(vec2(D * 0.025 / uScale, ev.z * 40.0)) - 0.5) * 110.0 * uScale * k;
  float dist = abs(wrap(S - s0) - path);
  float core = exp(-dist / (2.6 * uScale)) * 1.6 + exp(-dist / (16.0 * uScale)) * 0.6;
  float forkAt = 0.35 + 0.2 * ev.z;
  if (k > forkAt) {
    float fk = (k - forkAt) / (1.0 - forkAt);
    float side = ev.z > 0.5 ? 1.0 : -1.0;
    float branch = path + side * fk * 70.0 * uScale + (fbm(vec2(D * 0.04 / uScale, ev.z * 91.0)) - 0.5) * 40.0 * uScale * fk;
    float d2 = abs(wrap(S - s0) - branch);
    core += (exp(-d2 / (2.0 * uScale)) * 1.3 + exp(-d2 / (12.0 * uScale)) * 0.45) * (1.0 - fk);
  }
  float flicker = step(0.3, hash(vec2(floor(age * 30.0), ev.z * 10.0)));
  return core * flicker * exp(-age * 5.0) * (1.0 - k * 0.6);
}

vec4 scene() {
  float strike = bolt(uEv0) + bolt(uEv1) + bolt(uEv2) + bolt(uEv3);
  float charge = exp(-D / (2.5 * uScale)) * (0.25 + 0.35 * noise(vec2(S * 0.05, uTime * 3.0)));
  vec3 color = mix(tint(S), vec3(0.9, 0.95, 1.0), clamp(strike, 0.0, 1.0)) * (strike * 1.5 + charge);
  return vec4(color, clamp(strike * 1.5 + charge, 0.0, 1.0));
}
`,
  fireworks: /* glsl */ `
vec3 burst(vec4 ev, inout float alpha) {
  float age = uTime - ev.y;
  if (age < 0.0 || age > 2.2) return vec3(0.0);
  vec2 center = vec2(ev.x * L, (130.0 + 90.0 * ev.z) * uScale);
  vec2 q = vec2(wrap(S - center.x), D - center.y);
  float radius = 150.0 * uScale * (1.0 - exp(-age * 2.6)) * (0.7 + ev.w * 0.5);
  if (length(q) > radius + 30.0 * uScale) return vec3(0.0);
  float droop = age * age * 18.0 * uScale;
  float light = 0.0;
  for (int i = 0; i < 22; i++) {
    float a = TAU * (float(i) + hash(vec2(float(i), ev.z)) * 0.4) / 22.0;
    vec2 at = vec2(cos(a), sin(a)) * radius * (0.85 + 0.3 * hash(vec2(ev.z, float(i)))) - vec2(0.0, droop);
    float d = length(q - at);
    light += exp(-d * d / (14.0 * uScale * uScale)) * 1.6 + exp(-d / (7.0 * uScale)) * 0.25;
  }
  float flash = exp(-length(q) / (45.0 * uScale)) * exp(-age * 6.0) * 1.5;
  float fade = exp(-age * 1.6) * (1.0 - smoothstep(1.6, 2.2, age));
  float total = (light + flash) * fade;
  alpha = max(alpha, total);
  vec3 c = ev.z < 0.33 ? vivid(uColorA) : ev.z < 0.66 ? vivid(uColorB) : vec3(1.0);
  return mix(c, vec3(1.0), flash) * total;
}

vec4 scene() {
  float alpha = 0.0;
  vec3 color = burst(uEv0, alpha) + burst(uEv1, alpha) + burst(uEv2, alpha) + burst(uEv3, alpha);
  float line = exp(-D / (2.5 * uScale)) * 0.25;
  return vec4(color + tint(S) * line, clamp(max(alpha, line), 0.0, 1.0));
}
`,
};

export function isSceneLook(style: string): style is SceneLook {
  return (SCENE_LOOKS as readonly string[]).includes(style);
}

export function sceneFragment(look: SceneLook): string {
  const body = look in FLOATER_SHAPES ? floaters : bodies[look as keyof typeof bodies];
  return common + body.replaceAll("uScale", "Z");
}

export function sceneShape(look: SceneLook): number {
  return FLOATER_SHAPES[look] ?? 0;
}
