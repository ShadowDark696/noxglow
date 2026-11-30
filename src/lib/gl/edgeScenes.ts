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

interface SceneInfo {
  fn: string;
  reach: number;
  drops?: boolean;
}

const SCENES: Record<SceneLook, SceneInfo> = {
  snake: { fn: "rimFragment()", reach: 1.28 },
  twin: { fn: "rimFragment()", reach: 1.28 },
  lava: { fn: "lavaFragment()", reach: 2.0 },
  fireflies: { fn: "firefliesFragment()", reach: 1.6 },
  ripple: { fn: "rippleFragment()", reach: 1.5, drops: true },
  breath: { fn: "breathFragment()", reach: 1.4 },
  led: { fn: "ledFragment()", reach: 1.3 },
  leaks: { fn: "leaksFragment()", reach: 4.5 },
  smoke: { fn: "smokeFragment()", reach: 4.0 },
  hearts: { fn: "floaters(SHAPE_HEART)", reach: 3.6 },
  bubbles: { fn: "floaters(SHAPE_BUBBLE)", reach: 3.6 },
  stars: { fn: "floaters(SHAPE_STAR)", reach: 3.6 },
  confetti: { fn: "floaters(SHAPE_CONFETTI)", reach: 3.6 },
  notes: { fn: "floaters(SHAPE_NOTE)", reach: 3.6 },
  petals: { fn: "floaters(SHAPE_PETAL)", reach: 3.6 },
  butterflies: { fn: "floaters(SHAPE_BUTTERFLY)", reach: 3.6 },
  snow: { fn: "floaters(SHAPE_SNOW)", reach: 5.0 },
  fire: { fn: "fireFragment()", reach: 4.0 },
  lightning: { fn: "lightningFragment()", reach: 2.0, drops: true },
  fireworks: { fn: "fireworksFragment()", reach: 4.5, drops: true },
  rain: { fn: "rainFragment()", reach: 2.2 },
};

export const SCENE_LOOKS = Object.keys(SCENES) as SceneLook[];

export const edgeCommon = /* glsl */ `uniform vec2 uResolution;
uniform float uTime;
uniform float uIntensity;
uniform float uThickness;
uniform float uGlow;
uniform float uPlace;
uniform float uScale;
uniform vec3 uColorA;
uniform vec3 uColorB;
uniform float uDrift;
uniform float uBeat;
uniform float uPulse;
uniform float uSwell;
uniform float uHeadA;
uniform float uHeadB;
uniform float uSpan;
uniform float uTaper;
uniform float uWiggle;
uniform float uLook;
uniform float uBand;
uniform float uSparkle;
uniform vec4 uDrops;
uniform vec4 uDropAt;
uniform float uStill;

const float PI = 3.14159265358979;
const float CORNER = 12.0;
const int LOOK_SNAKE = 0, LOOK_TWIN = 1;

vec2 size;
float thick;
float band;
vec4 drops;
vec4 dropAt;

float sstep(float e0, float e1, float x) {
  float t = clamp((x - e0) / (e1 - e0), 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}

float saturate(float x) {
  return clamp(x, 0.0, 1.0);
}

float depthInside(vec2 p, vec2 box, float r) {
  vec2 q = abs(p - box * 0.5) - (box * 0.5 - r);
  float outside = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
  return max(-outside, 0.0);
}

float rimDistance(vec2 p, vec2 box, float bend, out float total) {
  float sw = box.x - 2.0 * bend;
  float sh = box.y - 2.0 * bend;
  float arc = bend * PI * 0.5;
  total = 2.0 * (sw + sh) + 4.0 * arc;
  float top = p.x - bend;
  float right = sw + arc + (p.y - bend);
  float bottom = sw + 2.0 * arc + sh + (box.x - bend - p.x);
  float left = 2.0 * sw + 3.0 * arc + sh + (box.y - bend - p.y);
  vec2 d = p - clamp(p, vec2(bend), box - bend);
  if (d.x != 0.0 && d.y != 0.0) {
    float turns = atan(d.y, d.x) / (PI * 0.5);
    if (d.x > 0.0 && d.y < 0.0) return sw + (turns + 1.0) * arc;
    if (d.x > 0.0) return sw + arc + sh + turns * arc;
    if (d.y > 0.0) return 2.0 * sw + 2.0 * arc + sh + (turns - 1.0) * arc;
    return 2.0 * sw + 3.0 * arc + 2.0 * sh + (turns + 2.0) * arc;
  }
  if (d.y < 0.0) return top;
  if (d.x > 0.0) return right;
  if (d.y > 0.0) return bottom;
  if (d.x < 0.0) return left;
  float nearest = min(min(p.y, box.x - p.x), min(box.y - p.y, p.x));
  if (nearest == p.y) return top;
  if (nearest == box.x - p.x) return right;
  if (nearest == box.y - p.y) return bottom;
  return left;
}

vec2 rimPlace(vec2 p, out float total) {
  float bend = min(size.x, size.y) * 0.2;
  float depth = depthInside(p, size, CORNER);
  float s = rimDistance(p, size, bend, total);
  return vec2(depth, s);
}

float body(float along, float head, float span, float taper) {
  float t = fract(head - along) / span;
  if (t >= 1.0) return 0.0;
  return sstep(0.0, 0.12, t) * pow(1.0 - t, taper) * 1.2;
}

vec2 pointOf(vec4 fragCoord) {
  return vec2(fragCoord.x, uResolution.y - fragCoord.y) / uScale;
}

vec2 litBy(float along) {
  int look = int(uLook + 0.5);
  if (look == LOOK_SNAKE) {
    return vec2(body(along, uHeadA, uSpan, uTaper), body(along, uHeadB, uSpan, uTaper));
  }
  if (look == LOOK_TWIN) {
    return vec2(body(along, uHeadA, uSpan, uTaper), body(-along, -uHeadB, uSpan, uTaper));
  }
  float b = 0.5 - 0.5 * cos(along * 2.0 * PI);
  return vec2(1.0 - b, b);
}

float hash(vec2 id, uint stream) {
  uvec3 v = uvec3(uint(int(id.x)), uint(int(id.y)), stream) * 1664525u + 1013904223u;
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  v ^= v >> 16u;
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  return float(v.x) * (1.0 / 4294967296.0);
}

float placeMask(vec2 p) {
  int place = int(uPlace + 0.5);
  if (place == 1) return sstep(size.y * 0.35, size.y * 0.75, p.y);
  if (place == 2) return 1.0 - sstep(size.y * 0.25, size.y * 0.65, p.y);
  if (place == 3) {
    float corner = length(vec2(min(p.x, size.x - p.x), min(p.y, size.y - p.y)));
    return 1.0 - sstep(170.0, 420.0, corner);
  }
  return 1.0;
}

vec2 rimPoint(float along, float depth, vec2 box, float bend) {
  float sw = box.x - 2.0 * bend;
  float sh = box.y - 2.0 * bend;
  float arc = bend * PI * 0.5;
  float s = fract(along) * (2.0 * (sw + sh) + 4.0 * arc);
  vec2 centre;
  float turns;
  if (s < sw) return vec2(bend + s, depth);
  s -= sw;
  if (s < arc) {
    centre = vec2(box.x - bend, bend);
    turns = s / arc - 1.0;
  } else if ((s -= arc) < sh) {
    return vec2(box.x - depth, bend + s);
  } else if ((s -= sh) < arc) {
    centre = box - bend;
    turns = s / arc;
  } else if ((s -= arc) < sw) {
    return vec2(box.x - bend - s, box.y - depth);
  } else if ((s -= sw) < arc) {
    centre = vec2(bend, box.y - bend);
    turns = 1.0 + s / arc;
  } else if ((s -= arc) < sh) {
    return vec2(depth, box.y - bend - s);
  } else {
    s -= sh;
    centre = vec2(bend);
    turns = s / arc - 2.0;
  }
  vec2 dir = vec2(cos(turns * PI * 0.5), sin(turns * PI * 0.5));
  return centre + dir * (bend - depth) / max(abs(dir.x), abs(dir.y));
}
`;

const library = /* glsl */ `#version 300 es
precision highp float;
precision highp int;
out vec4 outColor;
${edgeCommon}
vec4 finish(vec3 rgb, vec2 p) {
  float grain = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453);
  rgb = max(rgb + (grain - 0.5) / 255.0, 0.0);
  rgb *= uPulse * placeMask(p);
  return vec4(min(rgb, 1.0), saturate(max(rgb.r, max(rgb.g, rgb.b))));
}

vec2 wholeRim(float along) {
  float b = 0.5 - 0.5 * cos(along * 2.0 * PI);
  return vec2(1.0 - b, b);
}

vec3 rimTint(float along) {
  float b = 0.5 - 0.5 * cos(along * 2.0 * PI);
  return uColorA * (1.0 - b) + uColorB * b;
}

vec4 rimFragment() {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) return vec4(0.0);
  float along = place.y / total;
  vec2 lit = uStill > 0.5 ? wholeRim(along) : litBy(along);
  float a = lit.x;
  float b = lit.y;
  float strength = uStill > 0.5 ? 1.0 : max(a, b);
  if (strength <= 0.0) return vec4(0.0);
  float waves = max(round(total / 440.0), 1.0);
  float ripple = 1.0 + 0.28 * (1.0 - uStill) * sin(along * waves * 2.0 * PI - uWiggle);
  float reach = thick * ripple * mix(0.55, 1.0, saturate(strength)) * mix(0.15, 1.0, uIntensity) * uSwell;
  float core = exp(-depth / (reach * 0.12));
  float spread = reach * 0.6;
  float halo = exp(-(depth / spread) * (depth / spread));
  float fade = sstep(band, band * 0.75, depth);
  vec3 rgb = (uColorA * a + uColorB * b) * (core + halo * uGlow * 0.65) * fade;
  rgb += (a + b) * core * 0.15;
  if (int(uLook + 0.5) == LOOK_TWIN) {
    rgb += (uColorA + uColorB + 1.0) * min(a, b) * (core + halo) * 0.6 * fade;
  }
  return finish(rgb, p);
}

vec4 lavaFragment() {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) return vec4(0.0);
  float along = place.y / total;
  float t = uDrift;
  float field = 0.0;
  float warm = 0.0;
  for (int i = 0; i < 6; i++) {
    float k = float(i);
    float seed = hash(vec2(k, 3.0), 30u);
    float speed = (0.012 + 0.02 * hash(vec2(k, 5.0), 30u)) * (i % 2 == 0 ? 1.0 : -1.0);
    float centre = fract(seed + t * speed);
    float reachAlong = (160.0 + 220.0 * hash(vec2(k, 7.0), 30u)) * (0.8 + 0.25 * sin(t * 0.6 + k * 2.1));
    float gap = (fract(along - centre + 0.5) - 0.5) * total / reachAlong;
    float w = exp(-gap * gap * 2.0);
    field += w;
    warm += w * (i % 2 == 0 ? 0.0 : 1.0);
  }
  float b = field > 0.0001 ? warm / field : 0.0;
  vec3 tint = mix(uColorA, uColorB, b);
  float melt = sstep(0.25, 0.7, field);
  float reach = thick * (0.35 + 1.15 * min(field, 1.6)) * mix(0.15, 1.0, uIntensity) * uSwell;
  float core = exp(-depth / (reach * 0.16));
  float halo = exp(-(depth / reach) * (depth / reach));
  float fade = sstep(band, band * 0.75, depth);
  vec3 rgb = tint * (core + halo * uGlow) * fade * (0.12 + melt);
  rgb += core * 0.25 * melt;
  return finish(rgb, p);
}

vec4 firefliesFragment() {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) return vec4(0.0);
  float s = place.y;
  float along = s / total;
  const float cell = 34.0;
  float cells = max(floor(total / cell), 3.0);
  float here = floor(along * cells);
  float glow = 0.0;
  vec3 color = vec3(0.0);
  for (int n = -1; n <= 1; n++) {
    for (int layer = 0; layer < 2; layer++) {
      float c = mod(here + float(n) + cells, cells);
      vec2 id = vec2(c, float(layer));
      float wander = sin(uDrift * (0.6 + hash(id, 50u)) + hash(id, 51u) * 6.283) * cell * 0.7;
      float home = (c + hash(id, 52u)) * total / cells + wander;
      float rise = 6.0 + hash(id, 53u) * (band * 0.7) + sin(uDrift * (0.5 + hash(id, 54u)) + hash(id, 55u) * 6.283) * 10.0;
      float gap = fract((s - home) / total + 0.5) - 0.5;
      vec2 off = vec2(gap * total, depth - rise);
      float twinkle = pow(0.5 + 0.5 * sin(uTime * (0.8 + 1.6 * hash(id, 56u)) + hash(id, 57u) * 6.283), 3.0);
      float lit = mix(twinkle, 1.0, uBeat * 0.85);
      float r = 1.4 + hash(id, 58u) * 1.6;
      float d2 = dot(off, off);
      float spark = (exp(-d2 / (r * r)) * 1.6 + 0.35 * exp(-d2 / (16.0 * r * r))) * lit;
      glow += spark;
      color += spark * (hash(id, 59u) < 0.5 ? uColorA : uColorB);
    }
  }
  float line = exp(-depth / (thick * 0.1)) * 0.35;
  float fade = sstep(band, band * 0.8, depth);
  vec3 rgb = (color * (0.8 + 0.6 * uGlow) + glow * 0.25 + rimTint(along) * line) * fade;
  return finish(rgb, p);
}

vec4 rippleFragment() {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) return vec4(0.0);
  float along = place.y / total;
  float rings = 0.0;
  for (int i = 0; i < 4; i++) {
    float age = drops[i];
    if (age < 0.0) continue;
    float d = abs(fract(along - dropAt[i] + 0.5) - 0.5) * total;
    float front = age * 560.0;
    float width = 22.0 + 34.0 * age;
    float ring = (d - front) / width;
    float echo = (d - front * 0.6) / width;
    float splash = exp(-(d / 40.0) * (d / 40.0)) * exp(-age * 7.0);
    rings += (exp(-ring * ring) + 0.45 * exp(-echo * echo)) * exp(-age * 0.9) * 1.5 + splash * 1.6;
  }
  rings = min(rings, 1.6);
  float lift = saturate(rings);
  float reach = thick * mix(0.45, 1.3, lift) * mix(0.15, 1.0, uIntensity);
  float core = exp(-depth / (reach * 0.16));
  float halo = exp(-(depth / reach) * (depth / reach));
  float fade = sstep(band, band * 0.75, depth);
  vec3 rgb = rimTint(along) * (core + halo * uGlow) * fade * (0.28 + rings) + core * 0.3 * lift * fade;
  return finish(rgb, p);
}

vec4 breathFragment() {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) return vec4(0.0);
  float along = place.y / total;
  float breath = 0.5 - 0.5 * cos(uDrift * 0.9);
  breath = breath * breath * (3.0 - 2.0 * breath);
  float lift = 0.25 + 0.75 * breath;
  float reach = thick * mix(0.4, 1.35, lift) * mix(0.15, 1.0, uIntensity) * uSwell;
  float core = exp(-depth / (reach * 0.18));
  float halo = exp(-(depth / reach) * (depth / reach));
  float fade = sstep(band, band * 0.75, depth);
  float turn = fract(along + uDrift * 0.02);
  vec3 rgb = rimTint(turn) * (core + halo * uGlow) * fade * (0.3 + 0.8 * lift);
  return finish(rgb, p);
}

float softNoise(vec2 x) {
  vec2 cell = floor(x);
  vec2 f = fract(x);
  vec2 w = f * f * (3.0 - 2.0 * f);
  float a = hash(cell, 20u);
  float b = hash(cell + vec2(1, 0), 20u);
  float c = hash(cell + vec2(0, 1), 20u);
  float d = hash(cell + vec2(1, 1), 20u);
  return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}

float fbm(vec2 x) {
  float sum = 0.0;
  float weight = 0.5;
  for (int i = 0; i < 4; i++) {
    sum += weight * softNoise(x);
    x = x * 2.03 + 17.0;
    weight *= 0.5;
  }
  return sum / 0.9375;
}

vec4 ledFragment() {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) return vec4(0.0);
  float s = place.y;
  const float spacing = 20.0;
  float inset = 5.0 + thick * 0.08;
  float radius = 2.2 + thick * 0.025;
  float lamp = floor(s / spacing);
  vec2 off = vec2(s - (lamp + 0.5) * spacing, depth - inset);
  float dist = length(off);
  float at = (lamp + 0.5) * spacing / total;
  float chase = max(body(at, uHeadA, uSpan, uTaper), body(at, uHeadB, uSpan, uTaper));
  float level = 0.14 + 0.95 * saturate(chase) + 0.7 * uBeat;
  float block = floor(lamp / 5.0 + uDrift * 0.6);
  vec3 color = mod(block, 2.0) < 1.0 ? uColorA : uColorB;
  float bulb = exp(-(dist * dist) / (radius * radius));
  float halo = exp(-dist / (5.0 + thick * 0.12)) * 0.55 * (0.5 + uGlow);
  float wash = exp(-depth / (thick * 0.5)) * 0.12;
  float fade = sstep(band, band * 0.75, depth);
  vec3 rgb = (color * (bulb * 1.3 + halo) + bulb * 0.45) * level * fade + color * wash * level * fade;
  return finish(rgb, p);
}

vec4 leaksFragment() {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) return vec4(0.0);
  float bend = min(size.x, size.y) * 0.2;
  vec3 rgb = vec3(0.0);
  for (int i = 0; i < 4; i++) {
    float k = float(i);
    float speed = (0.006 + 0.01 * hash(vec2(k, 1.0), 70u)) * (i % 2 == 0 ? 1.0 : -1.0);
    float centre = fract(hash(vec2(k, 2.0), 70u) + uDrift * speed);
    vec2 c = rimPoint(centre, 0.0, size, bend);
    float radius = (240.0 + 200.0 * hash(vec2(k, 3.0), 70u)) * (0.6 + 0.4 * thick / 34.0);
    float swell = 0.45 + 0.55 * (0.5 + 0.5 * sin(uDrift * (0.35 + 0.2 * k) + k * 2.1));
    float d = length(p - c) / radius;
    float blob = exp(-d * d * 1.8) * swell;
    vec3 warm = mix(i % 2 == 0 ? uColorA : uColorB, vec3(1.0, 0.55, 0.22), 0.35);
    rgb += warm * blob;
  }
  rgb *= (0.55 + 0.5 * uGlow) * (1.0 + 0.5 * uBeat);
  rgb += rgb * (hash(floor(gl_FragCoord.xy * 0.5) + floor(uTime * 12.0), 71u) - 0.5) * 0.12;
  rgb *= sstep(band, band * 0.6, depth);
  return finish(rgb, p);
}

vec4 smokeFragment() {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) return vec4(0.0);
  float rise = size.y - p.y;
  float reach = thick * 3.4 * uSwell;
  vec2 q = vec2(p.x / 230.0 + uDrift * 0.04, rise / 150.0 - uDrift * 0.45);
  float curl = fbm(q + vec2(fbm(q * 1.7 + uDrift * 0.1), 0.0) * 0.8);
  float density = sstep(0.42, 0.85, curl) * exp(-rise / reach);
  vec3 tint = mix(uColorA, uColorB, softNoise(vec2(p.x / 600.0 + uDrift * 0.08, 5.0)));
  float base = exp(-rise / (thick * 0.14)) * 0.45;
  float fade = sstep(band, band * 0.7, depth);
  vec3 rgb = tint * (density * (0.7 + 0.6 * uGlow) + base) * fade;
  return finish(rgb, p);
}

const int SHAPE_HEART = 0, SHAPE_BUBBLE = 1, SHAPE_STAR = 2, SHAPE_CONFETTI = 3, SHAPE_NOTE = 4, SHAPE_PETAL = 5,
  SHAPE_BUTTERFLY = 6, SHAPE_SNOW = 7;

vec2 turned(vec2 q, float angle) {
  return vec2(cos(angle) * q.x - sin(angle) * q.y, sin(angle) * q.x + cos(angle) * q.y);
}

float ovalShape(vec2 q, vec2 r) {
  return (length(q / r) - 1.0) * min(r.x, r.y);
}

float boxShape(vec2 q, vec2 half_) {
  vec2 e = abs(q) - half_;
  return length(max(e, 0.0)) + min(max(e.x, e.y), 0.0);
}

float noteShape(vec2 q, float unit, bool pair) {
  float d = ovalShape(turned(q - vec2(-0.25, 0.55) * unit, 0.45), vec2(0.36, 0.26) * unit);
  d = min(d, boxShape(q - vec2(0.07, -0.05) * unit, vec2(0.045, 0.6) * unit));
  if (pair) {
    d = min(d, ovalShape(turned(q - vec2(0.75, 0.4) * unit, 0.45), vec2(0.36, 0.26) * unit));
    d = min(d, boxShape(q - vec2(1.07, -0.2) * unit, vec2(0.045, 0.6) * unit));
    d = min(d, boxShape(turned(q - vec2(0.57, -0.72) * unit, 0.15), vec2(0.55, 0.09) * unit));
  } else {
    d = min(d, ovalShape(turned(q - vec2(0.3, -0.38) * unit, -0.9), vec2(0.28, 0.08) * unit));
  }
  return d;
}

float butterflyShape(vec2 q, float unit, float open) {
  vec2 w = vec2(abs(q.x) / max(open, 0.15), q.y);
  float d = ovalShape(turned(w - vec2(0.5, -0.3) * unit, -0.5), vec2(0.5, 0.38) * unit);
  d = min(d, ovalShape(turned(w - vec2(0.38, 0.32) * unit, 0.4), vec2(0.34, 0.25) * unit));
  d *= max(open, 0.15);
  return min(d, ovalShape(q, vec2(0.07, 0.45) * unit));
}

float dot2(vec2 v) {
  return dot(v, v);
}

float heartShape(vec2 p) {
  p.x = abs(p.x);
  if (p.y + p.x > 1.0) return sqrt(dot2(p - vec2(0.25, 0.75))) - sqrt(2.0) / 4.0;
  return sqrt(min(dot2(p - vec2(0.0, 1.0)), dot2(p - 0.5 * max(p.x + p.y, 0.0)))) * sign(p.x - p.y);
}

float starShape(vec2 p, float r, float rf) {
  const vec2 k1 = vec2(0.809016994375, -0.587785252292);
  const vec2 k2 = vec2(-k1.x, k1.y);
  p.x = abs(p.x);
  p -= 2.0 * max(dot(k1, p), 0.0) * k1;
  p -= 2.0 * max(dot(k2, p), 0.0) * k2;
  p.x = abs(p.x);
  p.y -= r;
  vec2 ba = rf * vec2(-k1.y, k1.x) - vec2(0.0, 1.0);
  float h = clamp(dot(p, ba) / dot(ba, ba), 0.0, r);
  return length(p - ba * h) * sign(p.y * ba.x - p.x * ba.y);
}

vec4 floaters(int shape) {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) return vec4(0.0);
  float along = place.y / total;
  float bend = min(size.x, size.y) * 0.2;
  const float cellLength = 90.0;
  float cells = max(floor(total / cellLength), 4.0);
  float here = floor(along * cells);
  float lifetime = shape == SHAPE_CONFETTI ? 2.2 : 3.6;
  float scaleBy = 0.6 + 0.4 * thick / 34.0;
  vec3 rgb = vec3(0.0);
  for (int n = -1; n <= 1; n++) {
    for (int j = 0; j < 2; j++) {
      float c = mod(here + float(n) + cells, cells);
      float cycle = uDrift * 1.6 / lifetime + hash(vec2(c, float(j)), 81u) + 0.5 * float(j);
      float age = fract(cycle);
      vec2 id = vec2(c * 2.0 + float(j), floor(cycle));
      if (hash(id, 82u) > 0.55) continue;
      float sway = sin(age * 5.0 + hash(id, 86u) * 6.283) * 14.0;
      float at = fract((c + hash(id, 83u)) / cells + sway / total);
      float travel = band * (shape == SHAPE_CONFETTI ? 0.8 : 0.7);
      vec2 centre = shape == SHAPE_SNOW
        ? rimPoint(at, 8.0, size, bend) + vec2(sway * 0.6, age * travel)
        : rimPoint(at, 8.0 + age * travel, size, bend);
      vec2 q = p - centre;
      float unit = (7.0 + hash(id, 84u) * 8.0) * scaleBy * (1.0 + 0.35 * uBeat);
      float fade = sstep(0.0, 0.12, age) * (1.0 - sstep(0.55, 1.0, age));
      float far = dot(q, q) / (unit * unit);
      if (far > 20.0) continue;
      float within = 1.0 - sstep(8.0, 20.0, far);
      float d;
      vec3 color = hash(id, 85u) < 0.5 ? uColorA : uColorB;
      float shine = 0.0;
      if (shape == SHAPE_HEART) {
        d = heartShape(vec2(q.x, -q.y) / unit + vec2(0.0, 0.5)) * unit;
      } else if (shape == SHAPE_STAR) {
        float spin = (hash(id, 87u) - 0.5) * 1.2 + age * (hash(id, 88u) - 0.5) * 2.0;
        vec2 r = turned(q, spin);
        d = starShape(vec2(r.x, -r.y), unit, 0.45);
        color = mix(color, vec3(1.0), 0.25);
      } else if (shape == SHAPE_BUBBLE) {
        float ring = length(q) - unit * 1.2;
        d = abs(ring) - 0.9;
        shine = exp(-dot2(q - vec2(-0.45, -0.45) * unit * 1.2) / (unit * unit * 0.04)) * 1.2 + sstep(0.0, -unit, ring) * 0.08;
        color = mix(color, vec3(1.0), 0.3);
      } else if (shape == SHAPE_NOTE) {
        float tilt = (hash(id, 87u) - 0.5) * 0.6 + sin(age * 4.0 + hash(id, 88u) * 6.0) * 0.15;
        d = noteShape(turned(q, tilt), unit * 1.4, hash(id, 89u) < 0.4);
      } else if (shape == SHAPE_PETAL) {
        float spin = hash(id, 87u) * 6.283 + age * (1.5 + 2.0 * hash(id, 88u));
        vec2 r = turned(q, spin);
        float flip = 0.35 + 0.65 * abs(cos(age * 3.0 + hash(id, 89u) * 6.0));
        vec2 w = vec2(r.x / flip, r.y);
        d = (max(length(w - vec2(unit * 0.62, 0.0)), length(w + vec2(unit * 0.62, 0.0))) - unit) * flip;
        color = mix(color, vec3(1.0, 0.85, 0.9), 0.35);
      } else if (shape == SHAPE_BUTTERFLY) {
        float open = 0.2 + 0.8 * abs(sin(uTime * (9.0 + 4.0 * hash(id, 87u)) + hash(id, 88u) * 6.0));
        d = butterflyShape(turned(q, sway * 0.02), unit * 2.3, open);
      } else if (shape == SHAPE_SNOW) {
        d = length(q) - unit * 0.35;
        float a = atan(q.y, q.x);
        shine = pow(abs(cos(3.0 * a)), 24.0) * exp(-length(q) / (unit * 0.9)) * 0.6;
        color = mix(color, vec3(1.0), 0.6);
      } else {
        float spin = hash(id, 87u) * 6.283 + age * (4.0 + 6.0 * hash(id, 88u));
        vec2 half_ = vec2(unit * 0.9, unit * 0.38 * abs(cos(age * 9.0 + hash(id, 89u) * 6.0)) + 0.6);
        d = boxShape(turned(q, spin), half_);
        float pick = hash(id, 90u);
        color = pick < 0.4 ? uColorA : pick < 0.8 ? uColorB : vec3(1.0);
      }
      float fill = sstep(1.0, -0.7, d);
      float glow = exp(-max(d, 0.0) / (3.0 + unit * 0.3)) * 0.5 * uGlow * within;
      rgb += (color * (fill * 1.15 + glow) + shine) * fade;
    }
  }
  rgb += rimTint(along) * exp(-depth / (thick * 0.12)) * 0.3;
  rgb *= sstep(band, band * 0.8, depth);
  return finish(rgb, p);
}

vec4 fireFragment() {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) return vec4(0.0);
  float rise = size.y - p.y;
  float tall = thick * 2.6 * uSwell;
  float t = uDrift * 2.2;
  vec2 q = vec2(p.x / 70.0, rise / 90.0 - t);
  float flame = fbm(q + vec2(0.0, fbm(q * 0.5 + t * 0.3) * 0.6));
  float heat = saturate(flame * 1.25 - rise / tall);
  heat = sstep(0.05, 0.85, heat);
  vec3 ember = mix(uColorB, uColorA, sstep(0.1, 0.6, heat));
  vec3 rgb = mix(ember, vec3(1.0, 0.92, 0.7), sstep(0.65, 1.0, heat)) * heat * (0.8 + 0.5 * uGlow);
  rgb += mix(uColorA, vec3(1.0), 0.4) * exp(-rise / (thick * 0.15)) * 0.5;
  rgb *= sstep(band, band * 0.7, depth);
  return finish(rgb, p);
}

vec4 lightningFragment() {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) return vec4(0.0);
  float s = place.y;
  float along = s / total;
  vec3 rgb = rimTint(along) * exp(-depth / (thick * 0.1)) * 0.3;
  for (int i = 0; i < 4; i++) {
    float age = drops[i];
    if (age < 0.0 || age > 0.6) continue;
    float gap = (fract(along - dropAt[i] + 0.5) - 0.5) * total;
    float reach = 260.0 + 200.0 * hash(vec2(float(i), floor(dropAt[i] * 997.0)), 91u);
    if (abs(gap) > reach) continue;
    float seed = dropAt[i] * 131.0;
    float jag = (softNoise(vec2(s / 26.0, seed)) - 0.5) * 18.0 + (softNoise(vec2(s / 7.0, seed + 3.0)) - 0.5) * 6.0;
    float line = 10.0 + thick * 0.15 + jag;
    float d = abs(depth - line);
    float fork = abs(gap - (depth - 10.0) * 0.45 * (hash(vec2(seed, 1.0), 92u) - 0.5) * 2.0
      - (softNoise(vec2(depth / 14.0, seed + 7.0)) - 0.5) * 16.0);
    float forkReach = 60.0 + 80.0 * hash(vec2(seed, 2.0), 92u);
    float dd = min(d, depth < forkReach ? fork : 1e4);
    float flicker = step(0.3, hash(vec2(floor(uTime * 30.0), seed), 93u)) * 0.6 + 0.4;
    float life = exp(-age * 7.0) * flicker * (1.0 - sstep(reach * 0.6, reach, abs(gap)));
    float core = exp(-(dd * dd) / 1.6);
    float glow = exp(-dd / (6.0 + thick * 0.2)) * (0.5 + 0.6 * uGlow);
    rgb += (vec3(1.0) * core + mix(uColorA, vec3(0.85, 0.9, 1.0), 0.5) * glow) * life;
  }
  rgb *= sstep(band, band * 0.75, depth);
  return finish(rgb, p);
}

vec4 fireworksFragment() {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) return vec4(0.0);
  float along = place.y / total;
  float bend = min(size.x, size.y) * 0.2;
  vec3 rgb = rimTint(along) * exp(-depth / (thick * 0.1)) * 0.25;
  for (int i = 0; i < 4; i++) {
    float age = drops[i];
    if (age < 0.0 || age > 2.0) continue;
    float seed = dropAt[i] * 977.0;
    vec2 centre = rimPoint(dropAt[i], 70.0 + 90.0 * hash(vec2(seed, 1.0), 94u), size, bend);
    float radius = (120.0 + 80.0 * hash(vec2(seed, 2.0), 94u)) * (1.0 - exp(-age * 3.2));
    vec2 v = p - centre - vec2(0.0, 26.0 * age * age);
    float r = length(v);
    if (r > radius + 30.0) continue;
    const float rays = 22.0;
    float a = atan(v.y, v.x);
    float k = round(a / (2.0 * PI / rays));
    float ka = k * 2.0 * PI / rays;
    vec2 dir = vec2(cos(ka), sin(ka));
    float d = length(v - dir * radius);
    float back = dot(v, dir);
    float side = abs(dot(v, vec2(-dir.y, dir.x)));
    float streak = (back < radius && back > radius - 34.0 * exp(-age)) ? exp(-side * side / 2.0) * 0.8 : 0.0;
    float life = exp(-age * 1.6) * (0.75 + 0.25 * sin(uTime * 40.0 + k));
    float pick = hash(vec2(seed, 3.0), 94u);
    vec3 color = pick < 0.4 ? uColorA : pick < 0.8 ? uColorB : vec3(1.0);
    rgb += (mix(color, vec3(1.0), 0.35) * (exp(-d * d / 9.0) * 1.5 + streak) + color * exp(-d / 12.0) * 0.6 * uGlow) * life;
  }
  rgb *= sstep(band, band * 0.8, depth);
  return finish(rgb, p);
}

vec4 rainFragment() {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) return vec4(0.0);
  float along = place.y / total;
  vec3 rgb = rimTint(along) * exp(-depth / (thick * 0.1)) * 0.3;
  float fromSide = min(p.x, size.x - p.x);
  bool left = p.x < size.x * 0.5;
  const float laneWidth = 16.0;
  float lane = floor(fromSide / laneWidth);
  if (lane < 4.0) {
    float laneX = (lane + 0.5) * laneWidth;
    for (int j = 0; j < 4; j++) {
      vec2 id = vec2(lane + (left ? 0.0 : 10.0), float(j));
      float speed = 140.0 + 160.0 * hash(id, 95u);
      float span = size.y + 300.0;
      float head = fract(uDrift * speed / span * 0.9 + hash(id, 96u)) * span - 150.0;
      float trailLength = 30.0 + 50.0 * hash(id, 97u);
      float wobble = sin(head / 40.0 + hash(id, 98u) * 6.0) * 2.0;
      float dx = abs(fromSide - laneX - wobble);
      float dy = head - p.y;
      float trail = (dy > 0.0 && dy < trailLength) ? (1.0 - dy / trailLength) : 0.0;
      float drop = exp(-(dx * dx + dy * dy) / 5.0) * 1.3;
      float line = exp(-dx * dx / 0.8) * trail * trail * 0.5;
      float glow = exp(-dx / 5.0) * (trail * 0.4 + exp(-abs(dy) / 8.0) * 0.6) * uGlow;
      vec3 color = hash(id, 99u) < 0.5 ? uColorA : uColorB;
      rgb += (mix(color, vec3(1.0), 0.35) * (drop + line) + color * glow) * (1.0 + 0.5 * uBeat);
    }
  }
  rgb *= sstep(band, band * 0.8, depth);
  return finish(rgb, p);
}

`;

export function isSceneLook(style: string): style is SceneLook {
  return style in SCENES;
}

export function sceneReach(look: SceneLook): number {
  return SCENES[look].reach;
}

export function sceneDrops(look: SceneLook): boolean {
  return SCENES[look].drops ?? false;
}

export function sceneFragment(look: SceneLook): string {
  return `${library}
void main() {
  size = uResolution / uScale;
  thick = uThickness / uScale;
  band = uBand;
  drops = uDrops;
  dropAt = uDropAt;
  vec4 color = ${SCENES[look].fn};
  float presence = pow(clamp(uIntensity, 0.0, 1.0), 1.6);
  outColor = vec4(color.rgb * presence, color.a * presence);
}
`;
}
