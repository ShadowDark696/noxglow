import sparksSource from "@shared/edge/sparks.glsl?raw";
import { Geometry, type OGLRenderingContext } from "ogl";
import { edgeCommon } from "./edgeScenes";

const EMBER_SPACING = 34;

export const sparkVertex = `#version 300 es
precision highp float;
precision highp int;
in vec2 position;
in float mote;
out vec2 vLocal;
out float vStretch;
out vec3 vColor;
${edgeCommon}
${sparksSource}
void main() {
  size = uResolution / uScale;
  gl_Position = emberPlace(position, mote, vLocal, vStretch, vColor);
}
`;

export const sparkFragment = `#version 300 es
precision highp float;
precision highp int;
in vec2 vLocal;
in float vStretch;
in vec3 vColor;
out vec4 outColor;
${edgeCommon}
${sparksSource}
void main() {
  outColor = emberGlow(vLocal, vStretch, vColor);
}
`;

export function sparkSlots(width: number, height: number): number {
  const bend = Math.min(width, height) * 0.2;
  const total = 2 * (width + height - 4 * bend) + 2 * Math.PI * bend;
  return Math.max(Math.floor(total / EMBER_SPACING), 4);
}

export function sparkGeometry(gl: OGLRenderingContext, slots: number): Geometry {
  return new Geometry(gl, {
    position: { size: 2, data: new Float32Array([-1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, 1]) },
    mote: { size: 1, instanced: 1, data: Float32Array.from({ length: slots }, (_, index) => index) },
  });
}
