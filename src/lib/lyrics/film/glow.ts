import type { FilmEffect } from "./fx";
import { tone, WARM_FILM } from "./grade";

const GAMMA = 2.2222;

const LINEAR = `uniform sampler2D u_in;
uniform float u_gamma;
void main() {
  vec4 c = texture(u_in, v_uv);
  color = vec4(pow(max(c.rgb, 0.0), vec3(u_gamma)), c.a);
}`;

const MIX = `uniform sampler2D u_in;
uniform sampler2D u_a;
uniform sampler2D u_b;
uniform sampler2D u_c;
uniform sampler2D u_d;
uniform float u_strength;
uniform float u_gamma;
uniform vec3 u_tint;
void main() {
  vec4 base = texture(u_in, v_uv);
  vec3 halo = (texture(u_a, v_uv).rgb + texture(u_b, v_uv).rgb + texture(u_c, v_uv).rgb + texture(u_d, v_uv).rgb) * 0.25;
  vec3 lit = pow(max(base.rgb, 0.0), vec3(u_gamma)) + halo * u_tint * u_strength;
  float alpha = clamp(max(base.a, max(halo.r, max(halo.g, halo.b)) * u_strength), 0.0, 1.0);
  color = vec4(pow(lit, vec3(1.0 / u_gamma)), alpha);
}`;

const STEPS = [0.0625, 0.125, 0.25, 0.5];

export function glow(
  strength: number,
  reach: number,
  tint: [number, number, number] = [1, 1, 1],
  warmth = 0,
): FilmEffect {
  const finish = tone(WARM_FILM, warmth, true);
  const radius = 400 * reach;
  const amount = Math.pow(0.35 * 0.22 * strength, 1 / GAMMA);
  return (kit, input, frame) => {
    const scale = frame.unit / 720;
    const linear = kit.pass(LINEAR, { u_in: input }, { u_gamma: GAMMA });
    let last = linear;
    const levels = STEPS.map((step) => (last = kit.blur(last, radius * step * scale)));
    const lit = kit.pass(
      MIX,
      { u_in: input, u_a: levels[0]!, u_b: levels[1]!, u_c: levels[2]!, u_d: levels[3]! },
      { u_strength: amount * 4, u_gamma: GAMMA, u_tint: tint },
    );
    return finish(kit, lit, frame);
  };
}
