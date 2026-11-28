import type { FilmEffect } from "./fx";

export type Curves = [number[], number[], number[]];

export const WARM_FILM: Curves = [
  [0, 0.087, 0.184, 0.282, 0.551, 0.704, 0.952, 1, 1],
  [0, 0.094, 0.256, 0.426, 0.518, 0.662, 0.812, 0.987, 1],
  [0, 0.077, 0.45, 0.472, 0.588, 0.797, 0.978, 0.999, 1],
];

const TONE = `uniform sampler2D u_in;
uniform float u_red[9];
uniform float u_green[9];
uniform float u_blue[9];
uniform float u_mix;
uniform float u_cover;
float bend(float level, float knots[9]) {
  float spot = clamp(level, 0.0, 1.0) * 8.0;
  float low = min(floor(spot), 7.0);
  int at = int(low);
  return mix(knots[at], knots[at + 1], spot - low);
}
void main() {
  vec4 src = texture(u_in, v_uv);
  vec3 toned = vec3(bend(src.r, u_red), bend(src.g, u_green), bend(src.b, u_blue));
  float weight = mix(1.0, src.a, u_cover);
  color = vec4(mix(src.rgb, toned * weight, u_mix), src.a);
}`;

export function tone(curves: Curves, amount = 1, coverOnly = false): FilmEffect {
  return (kit, input) =>
    amount <= 0
      ? input
      : kit.pass(
          TONE,
          { u_in: input },
          {
            u_red: curves[0],
            u_green: curves[1],
            u_blue: curves[2],
            u_mix: amount,
            u_cover: coverOnly ? 1 : 0,
          },
        );
}
