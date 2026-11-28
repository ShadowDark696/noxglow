import type { FilmEffect } from "./fx";

const AXIS_A = [127, 223];
const AXIS_B = [223, -127];

const DOTS = `uniform sampler2D u_in;
uniform float u_texture;
uniform vec2 u_a;
uniform vec2 u_b;
uniform float u_long;
const float TAU = 6.2831853;
void main() {
  vec4 base = texture(u_in, v_uv);
  if (base.a <= 0.0) {
    color = vec4(0.0);
    return;
  }
  vec2 at = (gl_FragCoord.xy - u_size * 0.5) / u_long;
  float dot1 = 0.447 + 0.25 * (cos(TAU * dot(u_a, at)) + cos(TAU * dot(u_b, at)));
  vec3 straight = base.rgb / base.a;
  vec3 mixed = step(1.0, straight + dot1);
  color = vec4(mix(straight, mixed, u_texture) * base.a, base.a);
}`;

export function halftone(texture: number, coarse: number): FilmEffect {
  return (kit, input) =>
    kit.pass(
      DOTS,
      { u_in: input },
      {
        u_texture: texture,
        u_a: AXIS_A.map((value) => value / (1 + coarse)),
        u_b: AXIS_B.map((value) => value / (1 + coarse)),
        u_long: 2 * Math.min(kit.width, kit.height),
      },
    );
}
