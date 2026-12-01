import type { FilmEffect } from "./fx";

const DELAY_FRAMES = 12;
const BEAT = 0.4;

function chance(seed: number): number {
  const x = Math.sin(seed * 78.233 + 11.13) * 43758.5453;
  return x - Math.floor(x);
}

interface Pulse {
  since: number;
  strength: number;
}

function pulseAt(loop: number): Pulse | null {
  const slot = Math.floor(loop / BEAT);
  if (chance(slot) < 0.4) return null;
  const since = loop - slot * BEAT;
  const length = BEAT * (0.35 + 0.4 * chance(slot + 50));
  if (since > length) return null;
  return { since, strength: 0.4 + 0.6 * chance(slot + 100) };
}

const LIFT = `uniform sampler2D u_in;
uniform float u_zoom;
uniform float u_gain;
uniform float u_split;
void main() {
  vec2 at = (v_uv - 0.5) / u_zoom + 0.5;
  float spread = u_split * sin(v_uv.x * 3.14159265) * 0.25;
  vec4 mid = texture(u_in, at);
  vec4 warm = texture(u_in, at - vec2(spread, 0.0));
  vec4 cool = texture(u_in, at + vec2(spread, 0.0));
  float alpha = max(mid.a, (warm.a + cool.a) * 0.5);
  vec3 rgb = vec3(warm.r, mid.g, cool.b) * (1.0 + u_gain);
  color = vec4(min(rgb, vec3(alpha)), alpha);
}`;

const SMEAR = `uniform sampler2D u_in;
uniform float u_width;
void main() {
  vec4 sum = vec4(0.0);
  float weight = 0.0;
  for (int i = -16; i <= 16; i++) {
    float t = float(i) / 16.0;
    float w = 1.0 - t * t;
    sum += texture(u_in, v_uv + vec2(t * u_width / u_size.x, 0.0)) * w;
    weight += w;
  }
  color = sum / weight;
}`;

const LAYER = `uniform sampler2D u_in;
uniform sampler2D u_copy;
uniform float u_opacity;
void main() {
  vec4 top = texture(u_copy, v_uv) * u_opacity;
  color = top + texture(u_in, v_uv) * (1.0 - top.a);
}`;

export interface Echo {
  size: number;
  blur: number;
  luminance: number;
  chromatic: number;
  speed: number;
}

export function echo(look: Echo): FilmEffect {
  return (kit, input, frame) => {
    const loop = (frame.time * (0.5 + 1.5 * look.speed)) % (BEAT * 8);
    const number = Math.round(frame.time * 30);
    const pulse = pulseAt(loop);
    const since = pulse?.since ?? BEAT;
    const ghost = kit.pass(
      LIFT,
      { u_in: input },
      {
        u_zoom: 1 + 3.7 * look.size,
        u_gain: 1.8 * look.luminance * Math.exp(-since * 9),
        u_split: 0.03 * look.chromatic,
      },
    );
    const width = (0.05 + 0.2 * Math.exp(-since * 7)) * look.blur * frame.unit * kit.ratio;
    const smeared = width > 1 ? kit.pass(SMEAR, { u_in: ghost }, { u_width: width }) : ghost;
    kit.keep("echo", DELAY_FRAMES + 2, number, smeared);
    if (!pulse || number < DELAY_FRAMES) return input;
    return kit.pass(
      LAYER,
      { u_in: input, u_copy: kit.recall("echo", number - DELAY_FRAMES) ?? smeared },
      { u_opacity: pulse.strength },
    );
  };
}

const STORM = `uniform sampler2D u_in;
uniform float u_clock;
float noise(float x) {
  float i = floor(x);
  float f = fract(x);
  float a = fract(sin(i * 53.17) * 24631.7);
  float b = fract(sin((i + 1.0) * 53.17) * 24631.7);
  return mix(a, b, f * f * (3.0 - 2.0 * f)) * 2.0 - 1.0;
}
float spike(float t, float every, float shift) {
  float slot = floor((t + shift) / every);
  float roll = fract(sin(slot * 91.31 + shift) * 1731.7);
  float into = fract((t + shift) / every) * every;
  return step(0.55, roll) * exp(-into * 6.0) * step(into, 0.6);
}
void main() {
  float t = u_clock;
  float calm = 0.03 + 0.08 * abs(noise(t * 0.07 + 5.0));
  float shake = spike(t, 2.3, 0.0);
  float roll = spike(t, 3.7, 1.3);
  float split = spike(t, 1.9, 0.7);
  float band = noise(v_uv.y * 3.0 - t * 0.8);
  float slip = band * band * band * (0.004 + calm * 0.02) + noise(v_uv.y * 60.0 + t * 40.0) * shake * 0.03;
  vec2 at = vec2(fract(v_uv.x + slip), fract(v_uv.y + roll * 0.25 * noise(t * 13.0)));
  vec2 apart = (calm * 0.004 + split * 0.02) * vec2(0.84, 0.54);
  vec4 r = texture(u_in, at + apart);
  vec4 g = texture(u_in, at);
  vec4 b = texture(u_in, at - apart);
  float alpha = max(g.a, max(r.a, b.a));
  vec3 lit = vec3(r.r, g.g, b.b);
  float phase = v_uv.y * u_size.y * 1.6;
  lit *= 1.0 + 0.08 * vec3(cos(phase), cos(phase + 2.094), cos(phase + 4.189));
  vec2 grit = floor(v_uv * u_size / 4.0) + floor(t * 30.0) * vec2(3.0, 17.0);
  float flake = fract(sin(dot(grit, vec2(17.13, 61.71))) * 9137.3);
  lit += alpha * flake * (calm * 0.2 + (shake + roll + split) * 0.6);
  color = vec4(clamp(lit, vec3(0.0), vec3(alpha)), alpha);
}`;

export function storm(speed: number): FilmEffect {
  return (kit, input, frame) =>
    kit.pass(STORM, { u_in: input }, { u_clock: frame.time * (0.5 + 1.5 * speed) });
}

const FRAMED = `uniform sampler2D u_flash;
uniform sampler2D u_in;
void main() {
  vec2 q = abs(v_uv - 0.5) * 2.0;
  float box = pow(pow(q.x, 8.0) + pow(q.y, 8.0), 0.125);
  color = mix(texture(u_flash, v_uv), texture(u_in, v_uv), smoothstep(0.72, 0.94, box));
}`;

export function framedFlash(inner: FilmEffect, after: number, ahead: number): FilmEffect {
  return (kit, input, frame) =>
    frame.time < after
      ? input
      : kit.pass(FRAMED, {
          u_flash: inner(kit, input, { ...frame, time: frame.time + ahead }),
          u_in: input,
        });
}
