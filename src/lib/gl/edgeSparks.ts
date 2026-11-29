import { Geometry, type OGLRenderingContext } from "ogl";
import { edgeCommon } from "./edgeScenes";

const SPARK_PERIOD = 1.6;
const SPARK_CELL = 48;

export const sparkVertex = /* glsl */ `#version 300 es
precision highp float;
precision highp int;
in float position;
in float slot;
out float vHome;
out float vDrift;
out float vRadius;
out vec3 vColor;
${edgeCommon}
void main() {
  size = uResolution / uScale;
  vHome = 0.0;
  vDrift = 0.0;
  vRadius = 1.0;
  vColor = vec3(0.0);
  gl_Position = vec4(-2.0, -2.0, 0.0, 1.0);
  const float period = ${SPARK_PERIOD.toFixed(1)};
  float bend = min(size.x, size.y) * 0.2;
  float total = 2.0 * (size.x + size.y - 4.0 * bend) + 2.0 * PI * bend;
  float cells = max(floor(total / ${SPARK_CELL.toFixed(1)}), 3.0);
  int index = int(slot + 0.5);
  float cell = float(index >> 1);
  if (cell >= cells) return;
  float turn = floor(uTime / period) - float(index & 1);
  vec2 id = vec2(cell, turn);
  float appear = clamp((uSparkle - hash(id, 0u)) / 0.12, 0.0, 1.0);
  if (appear <= 0.0) return;
  float born = (turn + hash(id, 1u) * 0.5) * period;
  float life = 1.3 + hash(id, 2u) * 0.9;
  float age = uTime - born;
  if (age < 0.0 || age > life) return;
  float home = (cell + hash(id, 3u)) / cells;
  vec2 lit = litBy(home);
  if (lit.x + lit.y <= 0.0) return;
  float speed = 14.0 + hash(id, 4u) * 26.0;
  float sway = sin(age * (1.5 + hash(id, 5u) * 2.0) + hash(id, 6u) * 6.283) * (3.0 + hash(id, 7u) * 5.0);
  float fade = sstep(0.0, 0.15, age) * (1.0 - sstep(life * 0.45, life, age));
  float twinkle = 0.75 + 0.25 * sin(age * 9.0 + hash(id, 10u) * 6.283);
  vec3 tint = (uColorA * lit.x + uColorB * lit.y) / (lit.x + lit.y);
  vHome = fract(home + sway / total);
  vDrift = 2.0 + hash(id, 8u) * 6.0 + speed * age * (1.0 - 0.35 * age / life);
  vRadius = 1.1 + hash(id, 9u) * 1.1;
  float presence = pow(clamp(uIntensity, 0.0, 1.0), 1.6);
  vColor = mix(tint, vec3(1.0), 0.35) * fade * twinkle * appear * clamp((lit.x + lit.y) * 1.5, 0.0, 1.0)
    * presence * uPulse;
  vec2 centre = rimPoint(vHome, vDrift, size, bend);
  vColor *= placeMask(centre);
  int corner = int(position + 0.5);
  vec2 side = vec2(
    (corner == 1 || corner == 2 || corner == 4) ? 1.0 : -1.0,
    (corner == 2 || corner == 4 || corner == 5) ? 1.0 : -1.0
  );
  vec2 q = (centre + side * 15.0 * vRadius) / size;
  gl_Position = vec4(q.x * 2.0 - 1.0, 1.0 - q.y * 2.0, 0.0, 1.0);
}
`;

export const sparkFragment = /* glsl */ `#version 300 es
precision highp float;
precision highp int;
in float vHome;
in float vDrift;
in float vRadius;
in vec3 vColor;
out vec4 outColor;
${edgeCommon}
void main() {
  size = uResolution / uScale;
  band = uBand;
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) discard;
  float along = place.y / total;
  vec2 offset = vec2((fract(along - vHome + 0.5) - 0.5) * total, depth - vDrift);
  float r2 = vRadius * vRadius;
  float d2 = dot(offset, offset);
  if (d2 > 100.0 * r2) discard;
  vec2 lit = litBy(along);
  if (max(lit.x, lit.y) <= 0.0) discard;
  float glint = exp(-d2 / r2) + 0.22 * exp(-d2 / (9.0 * r2));
  vec3 light = vColor * glint * sstep(band, band * 0.75, depth);
  outColor = vec4(light, max(light.r, max(light.g, light.b)));
}
`;

export function sparkSlots(width: number, height: number): number {
  const bend = Math.min(width, height) * 0.2;
  const total = 2 * (width + height - 4 * bend) + 2 * Math.PI * bend;
  return 2 * Math.max(Math.floor(total / SPARK_CELL), 3) + 2;
}

export function sparkGeometry(gl: OGLRenderingContext, slots: number): Geometry {
  return new Geometry(gl, {
    position: { size: 1, data: new Float32Array([0, 1, 2, 3, 4, 5]) },
    slot: { size: 1, instanced: 1, data: Float32Array.from({ length: slots }, (_, index) => index) },
  });
}
