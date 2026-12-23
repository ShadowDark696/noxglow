const METAL = `
mat2 rot(float a) {
  float c = cos(a);
  float s = sin(a);
  return mat2(c, -s, s, c);
}

float swell(vec2 p, float t) {
  vec2 a = vec2(cos(t), sin(t));
  float s = 0.0;
  float k = 1.0;
  for (int i = 0; i < 5; i++) {
    float f = float(i);
    p += 1.1 * vec2(sin(p.y * 1.25 + a.x * 0.8 + f * 1.7), cos(p.x * 1.1 + a.y * 0.8 + f * 2.3)) / (1.0 + f * 0.35);
    s += k * sin(p.x * 0.9 + p.y * 0.6 + a.y * 0.4 + f);
    p = rot(0.9) * p * 1.18;
    k *= 0.62;
  }
  return s * 0.42;
}
`;

const NOISE = `
float hash(vec3 p) {
  p = fract(p * 0.3183099 + 0.1);
  p *= 17.0;
  return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}

vec4 corners(vec3 i) {
  vec4 x = fract((i.x + vec4(0.0, 1.0, 0.0, 1.0)) * 0.3183099 + 0.1) * 17.0;
  vec4 y = fract((i.y + vec4(0.0, 0.0, 1.0, 1.0)) * 0.3183099 + 0.1) * 17.0;
  float z = fract(i.z * 0.3183099 + 0.1) * 17.0;
  return fract(x * y * z * (x + y + z));
}

float noise(vec3 p) {
  vec3 i = floor(p);
  vec3 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  vec4 four = mix(corners(i), corners(i + vec3(0.0, 0.0, 1.0)), f.z);
  vec2 two = mix(four.xy, four.zw, f.y);
  return mix(two.x, two.y, f.x);
}

float cloud(vec3 p) {
  return noise(p) * 0.55 + noise(p * 2.1 + 4.0) * 0.29 + noise(p * 4.3 + 9.0) * 0.16;
}
`;

export const SCREEN_VERTEX = `
varying vec2 vUv;
void main() {
  vUv = position.xy * 0.5 + 0.5;
  gl_Position = vec4(position.xy, 1.0, 1.0);
}
`;

export const PLANE_VERTEX = `
varying vec2 vUv;
varying vec3 vAt;
varying vec3 vNormal2;
void main() {
  vUv = uv;
  vec4 at = modelMatrix * vec4(position, 1.0);
  vAt = at.xyz;
  vNormal2 = normalize(mat3(modelMatrix) * normal);
  gl_Position = projectionMatrix * viewMatrix * at;
}
`;

export const METAL_FRAGMENT = `
varying vec2 vUv;
uniform float uAspect;
uniform float uTime;
uniform float uTravel;
uniform float uGain;
uniform float uFlood;
uniform float uBeat;
uniform vec3 uWarm;
uniform vec3 uCool;
uniform vec3 uFloodTone;
uniform vec3 uSteel;
uniform vec2 uPointer;
${METAL}
float field(vec2 p) {
  return swell(p * rot(-0.42) * vec2(1.05, 1.6) + vec2(11.3 + uTravel * 0.55, 7.2 - uTravel * 0.8), uTime * 0.11);
}

float box(vec2 p, vec2 c, vec2 s, float b) {
  vec2 d = abs(p - c) - s;
  return 1.0 - smoothstep(-b, b, max(d.x, d.y));
}

vec3 room(vec3 d) {
  vec2 q = d.xy / (1.0 + abs(d.z)) - uPointer * 0.09;
  vec3 c = vec3(0.0015, 0.0018, 0.003);
  c += uSteel * vec3(1.0, 0.98, 0.95) * box(q, vec2(-0.34, 0.42), vec2(0.05, 0.34), 0.09) * 1.5;
  c += uSteel * vec3(1.0, 0.97, 0.93) * box(q, vec2(0.42, 0.5), vec2(0.22, 0.022), 0.05) * 1.1;
  c += uWarm * box(q, vec2(0.46, -0.3), vec2(0.15, 0.2), 0.26) * 1.9;
  c += uCool * box(q, vec2(-0.52, -0.36), vec2(0.2, 0.12), 0.28) * 1.5;
  return c;
}

void main() {
  vec2 p = (vUv * 2.0 - 1.0) * vec2(uAspect, 1.0);
  float e = 0.0035;
  float h = field(p);
  vec2 g = vec2(field(p + vec2(e, 0.0)) - h, field(p + vec2(0.0, e)) - h) / e;
  vec3 n = normalize(vec3(-g * 1.05, 1.0));
  vec3 v = normalize(vec3(p * 0.32, -1.0));
  float f = clamp(1.0 - dot(n, -v), 0.0, 1.0);
  vec3 c = vec3(0.003, 0.002, 0.004) + room(reflect(v, n)) * (0.3 + 0.85 * pow(f, 1.6));
  float vein = pow(smoothstep(0.15, -1.05, h), 2.4);
  c += uWarm * vein * (0.4 + 0.5 * uBeat);
  c *= 0.6 + 0.4 * smoothstep(-1.1, 0.5, h);
  float k = max(c.r, max(c.g, c.b)) + 0.0001;
  c *= (1.0 - exp(-k * 1.5)) / k;
  c = pow(c, vec3(0.4545));
  c = mix(c, c * c * (3.0 - 2.0 * c), 0.72);
  c = pow(max(c - 0.028, 0.0), vec3(2.2)) * uGain;
  float reach = uFlood * 3.0 - 1.5 - h * 0.62;
  float ink = smoothstep(-0.02, 0.02, reach);
  float lip = smoothstep(0.16, 0.0, abs(reach - 0.03)) * step(0.001, uFlood) * step(uFlood, 0.999);
  vec3 flood = uFloodTone * (0.92 + 0.1 * h + 0.06 * n.x);
  c = mix(c, flood, ink) + vec3(1.0, 0.6, 0.3) * lip * 0.7;
  gl_FragColor = vec4(c, 1.0);
}
`;

export const LETTER_FRAGMENT = `
varying vec2 vUv;
varying vec3 vAt;
uniform sampler2D uMap;
uniform float uAlpha;
uniform float uFill;
uniform vec3 uLit;
uniform vec3 uDim;
uniform vec4 uLamp;
void main() {
  float a = texture2D(uMap, vUv).a * uAlpha;
  if (a < 0.003) discard;
  float sung = smoothstep(vUv.x - 0.12, vUv.x + 0.02, uFill * 1.14 - 0.02);
  float d = length(vAt.xy - uLamp.xy);
  float lamp = uLamp.w / (1.0 + d * d * 0.55);
  vec3 c = mix(uDim, uLit, sung);
  c += vec3(1.0, 0.36, 0.1) * lamp * sung;
  gl_FragColor = vec4(c, a);
}
`;

export const SCREEN_FRAGMENT = `
varying vec2 vUv;
uniform sampler2D uMap;
uniform vec2 uBox;
uniform float uAlpha;
uniform float uMirror;
uniform float uBeat;
float outline(vec2 p) {
  vec2 d = abs(p) - uBox * 0.5 + 0.09;
  return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0) - 0.09;
}
void main() {
  vec2 p = (vUv - 0.5) * uBox;
  float d = outline(p);
  float w = fwidth(d);
  float a = smoothstep(w, -w, d) * uAlpha;
  if (a < 0.004) discard;
  vec2 uv = vec2(vUv.x, mix(vUv.y, 1.0 - vUv.y, uMirror));
  vec3 c = texture2D(uMap, uv).rgb;
  if (uMirror > 0.5) {
    vec2 s = vec2(0.006, 0.012) * (0.4 + (1.0 - vUv.y) * 2.0);
    c = (c + texture2D(uMap, uv + s).rgb + texture2D(uMap, uv - s).rgb + texture2D(uMap, uv + vec2(s.x, -s.y)).rgb
      + texture2D(uMap, uv + vec2(-s.x, s.y)).rgb) / 5.0;
    a *= pow(clamp(vUv.y, 0.0, 1.0), 2.6) * 0.42;
  } else {
    float s = atan(p.y / uBox.y, p.x / uBox.x) / 6.2831853;
    vec3 tone = mix(vec3(1.0, 0.3, 0.05), vec3(0.16, 0.18, 1.0), 0.5 + 0.5 * cos(6.2831853 * (s * 2.0)));
    c = c * 1.15 + tone * (exp(d * 26.0) * 1.5 + exp(d * 7.0) * 0.3) * (0.4 + 1.1 * uBeat);
  }
  gl_FragColor = vec4(c, a);
}
`;

export const HALO_FRAGMENT = `
varying vec2 vUv;
uniform vec2 uBox;
uniform vec2 uPlane;
uniform float uTime;
uniform float uBeat;
uniform float uAlpha;
void main() {
  vec2 p = (vUv - 0.5) * uPlane;
  vec2 q = abs(p) - uBox * 0.5 + 0.12;
  float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - 0.12;
  float s = atan(p.y / uBox.y, p.x / uBox.x) / 6.2831853;
  float wave = 0.5 + 0.5 * sin(s * 37.7 + uTime * 1.3) * sin(s * 18.85 - uTime * 0.9);
  float cool = 0.5 + 0.5 * cos(6.2831853 * (s * 2.0 - uTime * 0.06));
  vec3 tone = mix(vec3(1.0, 0.3, 0.05), vec3(0.8, 0.05, 0.16), smoothstep(0.0, 0.5, cool));
  tone = mix(tone, vec3(0.12, 0.13, 1.0), smoothstep(0.42, 1.0, cool));
  float open = smoothstep(-0.12, -0.02, d);
  d = max(d, 0.0);
  float reach = 0.16 + 0.16 * wave + 0.34 * uBeat;
  float glow = 1.6 * exp(-d / 0.035) + 0.85 * exp(-d / reach) + 0.16 * exp(-d / 0.7);
  vec2 rim = smoothstep(vec2(0.0), vec2(0.18), vUv) * smoothstep(vec2(0.0), vec2(0.18), 1.0 - vUv);
  gl_FragColor = vec4(tone * glow * (0.55 + 0.9 * uBeat) * rim.x * rim.y * open * uAlpha, 1.0);
}
`;

export const CARD_FRAGMENT = `
varying vec2 vUv;
varying vec3 vNormal2;
uniform sampler2D uMap;
uniform vec2 uBox;
uniform float uAlpha;
uniform float uFront;
void main() {
  vec2 p = (vUv - 0.5) * uBox;
  vec2 q = abs(p) - uBox * 0.5 + 0.13;
  float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - 0.13;
  float w = fwidth(d);
  float a = smoothstep(w, -w, d) * uAlpha;
  if (a < 0.02) discard;
  vec2 uv = gl_FrontFacing ? vUv : vec2(1.0 - vUv.x, vUv.y);
  float facing = vNormal2.z * (gl_FrontFacing ? 1.0 : -1.0);
  float face = gl_FrontFacing ? mix(0.12, 1.12, smoothstep(0.1, 1.0, facing)) : 0.055;
  vec3 c = texture2D(uMap, uv).rgb * face;
  c += vec3(1.0, 0.9, 0.82) * smoothstep(-0.018, -0.004, d) * (0.12 + 0.5 * uFront) * (0.4 + 0.6 * vUv.y);
  gl_FragColor = vec4(c, a);
}
`;

export const DUST_VERTEX = `
attribute vec4 aSeed;
varying vec3 vTone;
varying float vFade;
uniform sampler2D uMap;
uniform float uMorph;
uniform float uTime;
uniform float uPixel;
uniform float uBeat;
uniform float uSize;
void main() {
  vec3 art = texture2D(uMap, uv).rgb;
  float r = 0.12 + pow(aSeed.x, 0.62) * 3.1;
  float arm = floor(aSeed.y * 2.0) * 3.14159;
  float wander = (aSeed.z + aSeed.w + fract(aSeed.y * 37.0) + fract(aSeed.x * 53.0) - 2.0);
  float theta = arm + log(r + 0.12) * 2.35 + wander * 0.95 - uTime * 0.055 - uTime * 0.05 / (0.4 + r);
  float lift = (aSeed.w - 0.5) * (0.62 * exp(-r * 1.2) + 0.1);
  vec3 galaxy = vec3(cos(theta) * r, lift, sin(theta) * r);
  float c = cos(1.02);
  float s = sin(1.02);
  galaxy.yz = mat2(c, s, -s, c) * vec2(galaxy.y, galaxy.z);
  galaxy.xy = mat2(0.94, -0.34, 0.34, 0.94) * galaxy.xy;
  float go = clamp(uMorph * 1.7 - aSeed.w * 0.35 - uv.x * 0.35, 0.0, 1.0);
  go = go * go * (3.0 - 2.0 * go);
  float burst = sin(go * 3.14159);
  vec3 at = mix(position, galaxy, go);
  at += burst * vec3(sin(position.y * 3.0 + aSeed.x * 6.0), cos(position.x * 3.0 + aSeed.y * 6.0), aSeed.z * 2.4) * 0.55;
  vec4 view = modelViewMatrix * vec4(at, 1.0);
  gl_Position = projectionMatrix * view;
  float big = mix(1.0, 0.66 + 1.0 * pow(aSeed.z, 14.0), go);
  gl_PointSize = max(uSize * big * uPixel / -view.z, 1.0);
  vec3 core = vec3(1.0, 0.46, 0.13) * exp(-r * 1.35) * 4.6;
  vec3 dye = mix(vec3(1.0, 0.2, 0.04), vec3(1.0, 0.03, 0.3), smoothstep(0.35, 1.0, r + wander * 0.3));
  dye = mix(dye, vec3(0.05, 0.16, 1.0), smoothstep(0.9, 1.9, r + wander * 0.5));
  dye = mix(dye, vec3(0.6, 0.78, 1.0), step(0.965, aSeed.z));
  vTone = mix(art, art * 0.12 + dye * (0.35 + 3.1 * exp(-wander * wander * 7.0)) + core, go) * (1.0 + 0.7 * uBeat * go);
  vFade = mix(1.0, 0.62, go);
}
`;

export const DUST_FRAGMENT = `
varying vec3 vTone;
varying float vFade;
uniform float uAlpha;
void main() {
  vec2 p = gl_PointCoord * 2.0 - 1.0;
  float a = smoothstep(1.0, 0.25, dot(p, p)) * vFade * uAlpha;
  gl_FragColor = vec4(vTone * a, 1.0);
}
`;

export const FINAL_FRAGMENT = `
varying vec2 vUv;
uniform sampler2D uWorld;
uniform sampler2D uDepth;
uniform vec2 uSize;
uniform float uTime;
uniform float uBeat;
uniform vec3 uEye;
uniform mat4 uProject;
uniform mat4 uUnproject;
uniform vec3 uCenter;
uniform float uScale;
uniform float uBound;
uniform mat3 uSpin;
uniform float uMix;
uniform float uPhase;
uniform float uHeat;
uniform float uThrow;
uniform float uHalo;
uniform float uGhost;
uniform float uDay;
uniform float uShade;
uniform float uTrail;
uniform sampler2D uHead;
uniform sampler2D uBadges;
uniform float uLogos;
uniform float uVisible;
uniform vec2 uBox;
uniform vec4 uDrops[6];
uniform vec2 uPointer;
uniform float uLods;
${NOISE}
const float TAU = 6.2831853;
#define ZERO min(int(uTime), 0)

vec3 ember(float heat) {
  vec3 color = mix(vec3(0.0), vec3(0.3, 0.0, 0.05), smoothstep(0.0, 0.3, heat));
  color = mix(color, vec3(0.95, 0.07, 0.03), smoothstep(0.24, 0.5, heat));
  color = mix(color, vec3(1.0, 0.42, 0.05), smoothstep(0.46, 0.74, heat));
  return mix(color, vec3(1.0, 0.86, 0.5), smoothstep(0.74, 1.0, heat));
}

float smax(float a, float b, float k) {
  float h = max(k - abs(a - b), 0.0) / k;
  return max(a, b) + h * h * k * 0.25;
}

float smin(float a, float b, float k) {
  return -smax(-a, -b, k);
}

float crescent(vec3 q) {
  float away = mix(0.47, 2.15, pow(uPhase, 1.5));
  float bite = mix(0.8, 0.98, uPhase);
  return smax(length(q) - 1.0, bite - length(q.xy - vec2(0.76, 0.65) * away), 0.16);
}

float frame(vec3 q) {
  vec2 d = abs(q.xy) - uBox * 0.5 + 0.1;
  float r = length(max(d, 0.0)) + min(max(d.x, d.y), 0.0) - 0.1;
  vec2 k = abs(vec2(r - 0.1, q.z - 0.03)) - vec2(0.035, 0.05);
  return length(max(k, 0.0)) + min(max(k.x, k.y), 0.0) - 0.055;
}

float lens(vec3 q) {
  vec3 r = vec3(1.0, 1.0, 0.62);
  float a = length(q / r);
  float b = length(q / (r * r));
  return a * (a - 1.0) / max(b, 0.0001);
}

float column(vec3 q) {
  q.x += 0.26 * sin(q.y * 1.5 + uTime * 0.5);
  q.z += 0.26 * cos(q.y * 1.5 + uTime * 0.5);
  float r = 0.4 + 0.13 * sin(q.y * 2.3 - uTime * 0.7) + 0.05 * uBeat;
  return (length(q.xz) - r) * 0.78;
}

float drops(vec3 q) {
  float d = 9.0;
  for (int i = ZERO; i < 6; i++) d = smin(d, length(q - uDrops[i].xyz) - uDrops[i].w, 0.3 - 0.29 * uLogos);
  return d;
}

float ring(vec3 q) {
  float r = length(q.xy / vec2(0.72, 1.0)) - 0.79;
  float body = 0.215 + 0.018 * sin(atan(q.y, q.x) * 3.0 + uTime * 0.8);
  return length(vec2(r * 0.86, q.z)) - body;
}

float map(vec3 p) {
  vec3 q = uSpin * (p - uCenter) / uScale;
#if MORPH
  float stir = uMix * (1.0 - uMix) * 4.0;
  q += stir * 0.13 * sin(q.yzx * 3.3 + uTime * 1.7);
  float d = FROM_SHAPE(q);
  float next = TO_SHAPE(q);
#if FROM == 1 || TO == 1
  float gone = FROM == 1 ? 0.34 : 1.15;
  float born = TO == 1 ? 0.34 : 1.15;
  d = smin(d + gone * uMix * uMix, next + born * (1.0 - uMix) * (1.0 - uMix), 0.22);
#else
  d = mix(d, next, uMix);
#endif
  return d * 0.86 * uScale;
#else
  return FROM_SHAPE(q) * uScale;
#endif
}

vec3 slope(vec3 p) {
  vec3 sum = vec3(0.0);
  for (int i = ZERO; i < 4; i++) {
    vec3 e = 2.0 * vec3(float(((i + 3) >> 1) & 1), float((i >> 1) & 1), float(i & 1)) - 1.0;
    sum += e * map(p + e * 0.003);
  }
  return normalize(sum);
}

vec3 spectrum(float t) {
  return 0.5 + 0.5 * cos(TAU * (t + vec3(0.0, 0.33, 0.67)));
}

vec3 studio(vec3 d) {
  d = normalize(d + vec3(-uPointer * 0.35, 0.0));
  vec3 light = vec3(0.02, 0.035, 0.12) * smoothstep(-0.2, 1.0, d.y);
  float panel = smoothstep(0.1, 0.0, abs(dot(d, normalize(vec3(-0.75, 0.62, 0.0))) - 0.72) - 0.1);
  panel *= smoothstep(0.62, 0.3, abs(dot(d, normalize(vec3(0.62, 0.75, 0.1)))));
  light += vec3(1.0, 0.98, 0.95) * panel * smoothstep(-0.1, 0.4, d.z) * 1.7;
  light += vec3(0.35, 0.5, 1.0) * smoothstep(0.93, 1.0, dot(d, normalize(vec3(0.85, -0.25, 0.3)))) * 0.8;
  light += vec3(1.0, 0.4, 0.14) * smoothstep(0.86, 1.0, dot(d, normalize(vec3(-0.2, -0.95, 0.25)))) * 0.5;
  return light;
}

vec2 place(vec3 p) {
  vec4 q = uProject * vec4(p, 1.0);
  return q.xy / max(q.w, 0.2) * 0.5 + 0.5;
}

vec2 fold(vec2 uv) {
  return 1.0 - abs(1.0 - mod(uv, 2.0));
}

vec3 world(vec2 uv, float lod) {
  vec3 color = textureLod(uWorld, fold(uv), lod).rgb;
#if BADGES
  vec4 badge = textureLod(uBadges, fold(uv), lod);
  color = color * (1.0 - badge.a) + badge.rgb;
#endif
  return color;
}

float scout(vec3 rd) {
  vec3 oc = uEye - uCenter;
  float b = dot(oc, rd);
  float wide = uBound + 0.12;
  float disc = b * b - dot(oc, oc) + wide * wide;
  if (disc < 0.0) return -1.0;
  float end = -b + sqrt(disc);
  float t = max(-b - sqrt(disc), 0.02);
  float cone = 8.4 * 0.62 / uSize.y;
  for (int i = ZERO; i < 72; i++) {
    float d = map(uEye + rd * t);
    if (d < cone * t) return t;
    t += (d - cone * t * 0.5) * 0.94;
    if (t > end) return -1.0;
  }
  return t;
}

vec4 glass(vec2 uv, vec3 rd) {
  vec3 oc = uEye - uCenter;
  float b = dot(oc, rd);
  float disc = b * b - dot(oc, oc) + uBound * uBound;
  if (disc < 0.0 || uVisible < 0.01) return vec4(0.0);
  float end = -b + sqrt(disc);
  float t = max(-b - sqrt(disc), 0.02);
  if (end < 0.0) return vec4(0.0);
  float head = texelFetch(uHead, ivec2(gl_FragCoord.xy) / CELL, 0).r;
  if (head < 0.0) return vec4(0.0);
  t = max(t, head - 0.02);
  float z = textureLod(uDepth, uv, 0.0).r;
  if (z < 0.99999) {
    vec4 solidAt = uUnproject * vec4(uv * 2.0 - 1.0, z * 2.0 - 1.0, 1.0);
    end = min(end, length(solidAt.xyz / solidAt.w - uEye));
  }
  float pixel = 0.62 / uSize.y;
  float near = 9.0;
  float closest = t;
  float hit = 0.0;
  for (int i = ZERO; i < 44; i++) {
    float d = map(uEye + rd * t);
    float cone = d / (t * pixel);
    if (cone < near) {
      near = cone;
      closest = t;
    }
    if (d < 0.0009 * t * 0.4) {
      hit = 1.0;
      break;
    }
    t += d * 0.94;
    if (t > end) break;
  }
  float cover = hit > 0.5 ? 1.0 : smoothstep(1.5, 0.0, near);
  if (cover <= 0.0) return vec4(0.0);
  if (hit < 0.5) t = closest;
  if (t > end) return vec4(0.0);

  vec3 at = uEye + rd * t;
  vec3 n = slope(at);
  float facing = clamp(-dot(n, rd), 0.0, 1.0);
  vec3 inward = refract(rd, n, 1.0 / 1.42);
  float depth = 0.04 * uScale;
  for (int i = ZERO; i < 24; i++) {
    float d = -map(at + inward * depth);
    if (d < 0.003) break;
    depth += max(d, 0.01);
  }
  vec3 leave = at + inward * depth;
  vec3 wall = slope(leave);
  vec3 outward = refract(inward, -wall, 1.42);
  if (dot(outward, outward) < 0.1) outward = reflect(inward, -wall);
  float span = depth / uScale;

  vec3 fire = vec3(0.0);
  float veil = 0.0;
#if HEAT
  if (uHeat > 0.01) {
    float thick = 1.2 * (1.0 - exp(-span * 1.1));
    for (int i = ZERO; i < 6; i++) {
      vec3 q = uSpin * (at + inward * depth * (float(i) + 0.5) / 6.0 - uCenter) / uScale;
      vec3 flow = q * 1.35 + vec3(0.0, -uTime * 0.09, uTime * 0.05);
      float drift = noise(flow * 1.2 + 7.0) * 0.55 + noise(flow * 2.52 + 18.7) * 0.29 + 0.08;
      float body = cloud(flow + drift * 1.7);
      float pool = (dot(q, q) - 0.55) * 0.3 - dot(q.xy, vec2(0.76, 0.65)) * 0.62 * (1.0 - uPhase * 0.8);
      float heat = smoothstep(0.4, 0.94, body + pool * 0.44 + (uHeat - 0.5) * 0.2 + uBeat * 0.05 + uPhase * 0.045);
      fire += ember(heat) * heat * thick * 0.493;
      veil += heat * thick * 0.267;
    }
    fire *= smoothstep(0.0, 0.5, uHeat) * (0.8 + 0.5 * uHeat + 0.45 * uBeat);
  }
#endif

  vec2 from = place(leave);
  vec2 bend = place(leave + outward * uThrow) - from;
  vec3 seen = vec3(0.0);
  for (int i = 0; i < 3; i++) {
    float k = (float(i) - 1.0) * 0.035;
    seen.r += world(from + bend * (0.9 + k), 0.6).r;
    seen.g += world(from + bend * (1.0 + k), 0.6).g;
    seen.b += world(from + bend * (1.1 + k), 0.6).b;
  }
  seen /= 3.0;
  vec3 color = seen * exp(-span * mix(vec3(0.42, 0.4, 0.26), vec3(0.12, 0.16, 0.2), uDay));
  color *= 1.0 - clamp(veil, 0.0, 0.92) * smoothstep(0.0, 0.4, uHeat);
  color += fire;

  vec3 bounce = reflect(rd, n);
  float rim = pow(1.0 - facing, 3.0);
  color += world(place(at + bounce * 2.5), 3.5) * (0.06 + 0.7 * rim);
  color += studio(bounce) * (0.22 + 0.8 * rim);
  color += studio(outward) * 0.12;
  color += spectrum(facing * 1.9 + n.x * 0.55 + n.y * 0.3 + uTime * 0.015) * pow(1.0 - facing, 2.3) * mix(0.5, 0.3, uDay);
  color = mix(color, color * (0.12 + 0.88 * smoothstep(0.0, 0.62, facing)) + studio(bounce) * 0.5, uDay);
  return vec4(color, cover * uVisible);
}

vec3 bloom(vec2 uv) {
  vec3 sum = vec3(0.0);
  for (int i = 0; i < 4; i++) {
    float lod = uLods + float(i);
    vec2 s = exp2(lod) / uSize * 0.75;
    vec3 a = textureLod(uWorld, uv + s * vec2(0.4, 0.9), lod).rgb + textureLod(uWorld, uv + s * vec2(-0.9, 0.4), lod).rgb
      + textureLod(uWorld, uv + s * vec2(-0.4, -0.9), lod).rgb + textureLod(uWorld, uv + s * vec2(0.9, -0.4), lod).rgb;
    sum += a * 0.25;
  }
  return sum * 0.25;
}

#if COARSE
void main() {
  vec4 far = uUnproject * vec4(gl_FragCoord.xy * float(CELL) / uSize * 2.0 - 1.0, 1.0, 1.0);
  gl_FragColor = vec4(uVisible < 0.01 ? -1.0 : scout(normalize(far.xyz / far.w - uEye)), 0.0, 0.0, 1.0);
}
#else
void main() {
  vec2 uv = vUv;
  vec4 far = uUnproject * vec4(uv * 2.0 - 1.0, 1.0, 1.0);
  vec3 rd = normalize(far.xyz / far.w - uEye);
  vec3 color = texture2D(uWorld, uv).rgb;
  vec3 soft = bloom(uv);
  color += soft * mix(0.34, 0.0, uDay) + max(soft - 0.25, 0.0) * mix(0.8, 0.0, uDay);
  float across = length(cross(rd, uCenter - uEye)) / uScale;
  color += mix(vec3(0.2, 0.2, 0.9), vec3(1.0, 0.24, 0.06), 0.35 + 0.65 * uHeat)
    * exp(-max(across - 0.8, 0.0) * 1.7) * uHalo * (0.2 + 0.32 * uBeat);
#if FROM == 0 || TO == 0
  vec3 disc = (uEye + rd * ((uCenter.z - uEye.z) / rd.z) - uCenter) / uScale;
  color = mix(color, vec3(0.82, 0.68, 0.64), smoothstep(0.02, -0.02, crescent(disc)) * uGhost * 0.9);
#endif
  float low = smoothstep(0.62, 0.05, uv.y);
  color *= 1.0 - uShade * low * 0.86;
  color *= 1.0 - uShade * smoothstep(0.86, 1.0, uv.y) * 0.72;
#if DAY
  if (uDay > 0.01) {
    vec3 floorAt = uEye + rd * ((uCenter.z - uEye.z) / rd.z) + vec3(-0.2, 0.26, 0.0) * uScale;
    color *= 1.0 - 0.5 * uDay * smoothstep(0.3 * uScale, -0.2 * uScale, map(floorAt));
  }
#endif
#if BADGES
  vec4 aura = textureLod(uBadges, uv, uLods + 0.6) * 0.6 + textureLod(uBadges, uv, uLods + 1.8) * 0.4;
  color = color * (1.0 - 0.72 * aura.a) + aura.rgb * aura.rgb * 0.5;
#endif
  vec4 body = vec4(0.0);
#if GLASS
  body = glass(uv, rd);
  body.rgb *= 1.0 - uTrail * low * 0.9;
  color = mix(color, body.rgb, body.a);
#endif
  float peak = max(color.r, max(color.g, color.b)) + 0.0001;
  color *= mix((1.0 - exp(-peak * 1.55)) / peak, min(1.0, 1.0 / peak), uDay);
  float grey = dot(color, vec3(0.2126, 0.7152, 0.0722));
  color = max(mix(vec3(grey), color, 1.3 - 0.3 * uDay), 0.0);
#if BADGES
  vec4 badge = texture2D(uBadges, uv) * (1.0 - body.a);
  color = color * (1.0 - badge.a) + badge.rgb;
#endif
  vec2 v = uv - 0.5;
  color *= 1.0 - dot(v, v) * mix(0.75, 0.12, uDay);
  color = pow(color, vec3(0.4545));
  color += (hash(vec3(gl_FragCoord.xy, fract(uTime))) - 0.5) / 110.0;
  gl_FragColor = vec4(color, 1.0);
}
#endif
`;

export const COPY_FRAGMENT = `
varying vec2 vUv;
uniform sampler2D uMap;
void main() {
  gl_FragColor = vec4(texture2D(uMap, vUv).rgb, 1.0);
}
`;

export const BADGE_VERTEX = `
varying vec3 vAt;
varying vec3 vSpot;
varying vec3 vNormal2;
varying vec3 vLeft;
varying vec3 vUp;
varying vec3 vOut;
void main() {
  vSpot = position;
  vec4 at = modelMatrix * vec4(position, 1.0);
  vAt = at.xyz;
  vec3 bent = normalize(normal + vec3(position.xy * 0.3 * step(0.98, normal.z), 0.0));
  mat3 turn = mat3(modelMatrix);
  vNormal2 = turn * bent;
  vLeft = normalize(turn[0]);
  vUp = normalize(turn[1]);
  vOut = normalize(turn[2]);
  gl_Position = projectionMatrix * viewMatrix * at;
}
`;

export const BADGE_FRAGMENT = `
varying vec3 vAt;
varying vec3 vSpot;
varying vec3 vNormal2;
varying vec3 vLeft;
varying vec3 vUp;
varying vec3 vOut;
uniform sampler2D uWorld;
uniform sampler2D uMarks;
uniform mat4 uProject;
uniform vec3 uEye;
uniform vec2 uPointer;
uniform float uBeat;
uniform vec3 uGlow;
uniform vec3 uTint;
uniform vec3 uDeep;
uniform vec3 uInk;
uniform float uClear;
uniform float uHalf;
uniform int uSlot;

vec2 sheet(vec2 p) {
  p = clamp(p * 0.8, -0.985, 0.985);
  vec2 cell = vec2(float(uSlot % 3), float(uSlot / 3));
  return textureLod(uMarks, (cell + vec2(0.5 + p.x * 0.5, 0.5 - p.y * 0.5)) / vec2(3.0, 2.0), 0.0).rg * 1.25;
}

vec2 place(vec3 p) {
  vec4 q = uProject * vec4(p, 1.0);
  return clamp(q.xy / max(q.w, 0.2) * 0.5 + 0.5, 0.0, 1.0);
}

float slab(vec2 q, vec2 middle, vec2 size, float blur) {
  vec2 d = abs(q - middle) - size;
  return 1.0 - smoothstep(-blur, blur, max(d.x, d.y));
}

vec3 studio(vec3 d) {
  vec2 q = d.xy / (1.0 + max(d.z, -0.6)) - uPointer * 0.12;
  vec3 light = vec3(0.05, 0.06, 0.1) * smoothstep(-0.6, 0.9, q.y);
  light += vec3(1.0, 0.98, 0.95) * slab(q, vec2(-0.34, 0.56), vec2(0.3, 0.1), 0.03) * 4.2;
  light += vec3(0.8, 0.88, 1.0) * slab(q, vec2(0.66, 0.1), vec2(0.045, 0.42), 0.03) * 3.4;
  light += vec3(1.0, 0.72, 0.5) * slab(q, vec2(-0.1, -0.78), vec2(0.42, 0.05), 0.06) * 1.6;
  return light;
}

void main() {
  vec3 n = normalize(vNormal2);
  vec3 ray = normalize(vAt - uEye);
  float facing = clamp(-dot(n, ray), 0.0, 1.0);
  float gleam = 0.045 + 0.955 * pow(1.0 - facing, 5.0);
  vec3 bounce = reflect(ray, n);
  vec3 mirror = studio(bounce) + textureLod(uWorld, place(vAt + bounce * 2.0), 3.0).rgb;
  vec3 sun = normalize(vec3(-0.42, 0.72, 0.56));
  float lit = dot(n, sun);
#if INLAY
  float wrap = smoothstep(-0.55, 0.95, lit);
  vec3 color = uInk * mix(0.5, 1.12, wrap);
  color = mix(color, uTint * (0.35 + 0.5 * wrap), 0.42 * pow(1.0 - facing, 1.5));
  color += mirror * gleam * 0.8;
#else
  mat3 turn = mat3(vLeft, vUp, vOut);
  vec3 inward = refract(ray, n, 1.0 / 1.46);
  vec3 way = inward * turn;
  float run = (vSpot.z + uHalf) / max(-way.z, 0.25);
  vec2 back = vSpot.xy + way.xy * run;
  vec2 far = sheet(back);
  vec2 near = sheet(vSpot.xy);
  float wall = exp(min(far.x, 0.0) * 13.0);
  float seam = smoothstep(0.045, 0.0, abs(far.x + 0.1));
  float sink = smoothstep(-0.75, 0.95, dot(back, vec2(0.45, -0.72)));
  float front = smoothstep(0.96, 0.999, dot(n, vOut) + 0.02);
  float shade = smoothstep(-0.02, 0.17, sheet(vSpot.xy - vec2(0.05, -0.075)).y);
  float ghost = smoothstep(-0.03, 0.12, sheet(back - vec2(0.03, -0.05)).y);
  vec3 color = mix(uDeep, uTint, 0.1 + 0.9 * sink);
  color += uTint * wall * 0.5 + uGlow * uTint * seam * 0.55;
  color += uGlow * uTint * sink * sink * 0.7 * (0.8 + 0.6 * uBeat);
  color *= mix(1.0, mix(0.42, 1.0, shade), front) * mix(0.72, 1.0, ghost);
  vec3 seen = textureLod(uWorld, place(vAt + inward * 0.9), 2.4).rgb;
  color += seen * mix(uTint, vec3(1.0), uClear) * mix(0.45, 0.95, max(wall, uClear));
  float lip = pow(1.0 - facing, 2.0);
  color += uGlow * uTint * lip * (0.25 + 0.75 * smoothstep(-0.4, 0.8, lit));
  color += mirror * gleam;
#endif
  float peak = max(color.r, max(color.g, color.b)) + 0.0001;
  float held = peak < 0.7 ? peak : 0.7 + 0.3 * (1.0 - exp(-(peak - 0.7) / 0.3));
  color = mix(color * held / peak, vec3(held), smoothstep(1.0, 3.0, peak) * 0.6);
  gl_FragColor = vec4(color, 1.0);
}
`;
