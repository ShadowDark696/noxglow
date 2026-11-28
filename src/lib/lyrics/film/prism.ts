import type { FilmEffect } from "./fx";

const STAY = 0.58;
const PULL = 0.98;
const TURN = 0.0115;
const STEPS = 14;

const WARP = `
const vec2 CENTRE = vec2(1.0, 0.5);
vec2 warp(vec2 uv, float pull, float turn, float aspect) {
  vec2 d = (uv - CENTRE) * pull;
  d.y /= aspect;
  float s = sin(turn), c = cos(turn);
  d = vec2(c * d.x - s * d.y, s * d.x + c * d.y);
  d.y *= aspect;
  return CENTRE + d;
}`;

const SPLIT = `uniform sampler2D u_in;
uniform float u_colour;
uniform float u_pull;
void main() {
  vec4 sum = texture(u_in, v_uv);
  vec3 total = vec3(1.0);
  vec2 d = v_uv - vec2(1.0, 0.5);
  float pull = 1.0;
  for (int i = 1; i < 8; i++) {
    pull *= u_pull;
    float t = float(i) / 7.0;
    vec3 tint = t < 0.5 ? mix(vec3(1.0, 0.8, 0.0), vec3(0.0, 1.0, 0.0), t * 2.0) : mix(vec3(0.0, 1.0, 0.0), vec3(0.0, 0.8, 1.0), t * 2.0 - 1.0);
    tint = mix(vec3(1.0), tint, 0.5 * u_colour);
    sum.rgb += texture(u_in, vec2(1.0, 0.5) + d * pull).rgb * tint;
    total += tint;
  }
  color = vec4(sum.rgb / total, 1.0);
}`;

const CARRY = `uniform sampler2D u_now;
uniform sampler2D u_last;
uniform float u_pull;
uniform float u_turn;
uniform float u_stay;
uniform float u_aspect;
${WARP}
void main() {
  color = mix(texture(u_now, v_uv), texture(u_last, warp(v_uv, u_pull, u_turn, u_aspect)), u_stay);
}`;

const FRESH = `uniform sampler2D u_now;
uniform float u_pull;
uniform float u_turn;
uniform float u_stay;
uniform float u_steps;
uniform float u_aspect;
${WARP}
void main() {
  vec2 uv = v_uv;
  vec4 sum = vec4(0.0);
  float weight = 1.0 - u_stay;
  for (float i = 0.0; i < u_steps; i += 1.0) {
    sum += texture(u_now, uv) * weight;
    weight *= u_stay;
    uv = warp(uv, u_pull, u_turn, u_aspect);
  }
  color = sum + texture(u_now, uv) * weight;
}`;

const ADD = `uniform sampler2D u_in;
uniform sampler2D u_trail;
uniform float u_gain;
void main() {
  vec4 a = texture(u_in, v_uv);
  vec3 lit = clamp(texture(u_trail, v_uv).rgb * u_gain, 0.0, 1.0);
  vec4 b = vec4(lit, max(lit.r, max(lit.g, lit.b)));
  color = a + b - a * b;
}`;

export function prismTrail(amount: number, colour = 1): FilmEffect {
  let seen: { time: number; number: number; before: number } | null = null;
  return (kit, input, frame) => {
    const number = Math.round(frame.time * 240);
    const same = seen !== null && seen.number === number;
    const before = same ? seen!.before : (seen?.number ?? -1);
    const flowing = seen !== null && !same && frame.time > seen.time && frame.time - seen.time < 0.1;
    seen = { time: frame.time, number, before: same || flowing ? before : -1 };
    const last = same || flowing ? kit.recall("prism", before) : undefined;
    const soft = kit.blur(input, 0.005 * frame.unit);
    const reach = amount * 2;
    const pull = 1 - (1 - PULL) * reach;
    const split = kit.pass(SPLIT, { u_in: soft }, { u_colour: colour, u_pull: pull });
    const values = {
      u_pull: pull,
      u_turn: TURN * reach,
      u_stay: STAY,
      u_steps: STEPS,
      u_aspect: kit.width / kit.height,
    };
    const trail = last
      ? kit.pass(CARRY, { u_now: split, u_last: last }, values)
      : kit.pass(FRESH, { u_now: split }, values);
    kit.keep("prism", 4, number, trail);
    return kit.pass(ADD, { u_in: input, u_trail: kit.blur(trail, 0.003 * frame.unit) }, { u_gain: 0.68 });
  };
}
