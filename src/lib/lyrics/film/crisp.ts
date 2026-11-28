import type { FilmEffect } from "./fx";

const RIM_SHIFT = 0.002;
const RIM_GAIN = 0.7;

const RECOLOUR = `uniform sampler2D u_in;
uniform sampler2D u_colour;
void main() {
  vec4 c = texture(u_in, v_uv);
  vec4 b = texture(u_colour, v_uv);
  vec3 tone = clamp(c.rgb / max(c.a, 0.0001), 0.0, 1.0);
  vec3 hue = clamp(b.rgb / max(b.a, 0.0001), 0.0, 1.0);
  float from_ = (max(tone.r, max(tone.g, tone.b)) + min(tone.r, min(tone.g, tone.b))) * 0.5;
  float to = (max(hue.r, max(hue.g, hue.b)) + min(hue.r, min(hue.g, hue.b))) * 0.5;
  float room = (1.0 - abs(2.0 * from_ - 1.0)) / max(1.0 - abs(2.0 * to - 1.0), 0.0001);
  color = vec4(clamp(from_ + (hue - to) * room, 0.0, 1.0) * c.a, c.a);
}`;

const SHARPEN = `uniform sampler2D u_in;
uniform sampler2D u_soft;
uniform float u_amount;
void main() {
  vec4 c = texture(u_in, v_uv);
  vec3 rgb = c.rgb + (c.rgb - texture(u_soft, v_uv).rgb) * u_amount;
  color = vec4(clamp(rgb, vec3(0.0), vec3(c.a)), c.a);
}`;

const RIM = `uniform sampler2D u_in;
uniform vec2 u_by;
uniform float u_gain;
void main() {
  vec4 c = texture(u_in, v_uv);
  float rim = max(c.a - texture(u_in, v_uv + u_by).a, 0.0) * u_gain;
  color = vec4(min(max(c.rgb, vec3(rim)), vec3(c.a)), c.a);
}`;

const SPECKS = `uniform sampler2D u_in;
uniform float u_shift;
uniform float u_specks;
uniform float u_seed;
float hash(vec2 p) {
  vec3 q = fract(vec3(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
void main() {
  vec4 here = texture(u_in, v_uv);
  vec4 aside = texture(u_in, v_uv + vec2(u_shift, 0.0));
  vec3 picked = vec3(aside.r, aside.g, here.b);
  float a = max(here.a, aside.a);
  vec2 cell = floor(gl_FragCoord.xy / vec2(5.0, 2.0)) + u_seed * 17.0;
  float fleck = step(0.992, hash(cell));
  float grain = hash(gl_FragCoord.xy + u_seed * 31.0);
  float n = clamp((grain * 0.1 + fleck * 0.8) * u_specks, 0.0, 0.95);
  color = vec4(min(picked / (1.0 - n), vec3(a)), a);
}`;

export function softCrisp(soft: number, crisp: number): FilmEffect {
  return (kit, input, frame) => {
    const reach = (Math.max(kit.width, kit.height) / 1080) * 3.2 * soft;
    const colour = kit.blur(input, 4 * reach);
    const toned = kit.blur(kit.pass(RECOLOUR, { u_in: input, u_colour: colour }), 0.5 * reach);
    if (crisp <= 0) return toned;
    const once = kit.pass(
      SHARPEN,
      { u_in: toned, u_soft: kit.blur(toned, 0.8 * reach) },
      { u_amount: 1.42 * crisp },
    );
    const twice = kit.pass(
      SHARPEN,
      { u_in: once, u_soft: kit.blur(once, 2 * (frame.unit / 1080)) },
      { u_amount: 5 * crisp },
    );
    return kit.pass(
      RIM,
      { u_in: twice },
      {
        u_by: [(-RIM_SHIFT * frame.unit) / kit.width, (RIM_SHIFT * frame.unit) / kit.height],
        u_gain: RIM_GAIN * crisp,
      },
    );
  };
}

export function specks(shift: number, amount: number): FilmEffect {
  return (kit, input, frame) =>
    kit.pass(
      SPECKS,
      { u_in: input },
      {
        u_shift: (shift * frame.unit) / kit.width,
        u_specks: amount,
        u_seed: Math.floor(frame.time * 15) % 30,
      },
    );
}
