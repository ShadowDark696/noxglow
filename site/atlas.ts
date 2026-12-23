import * as THREE from "three";
import { SIDE, measureMarks } from "./marks";

function measured(): Promise<Float32Array> {
  return new Promise((resolve) => {
    const alone = (): void => resolve(measureMarks());
    try {
      const worker = new Worker(new URL("./marks.worker.ts", import.meta.url), { type: "module" });
      worker.onmessage = ({ data }: MessageEvent<Float32Array>) => {
        worker.terminate();
        resolve(data);
      };
      worker.onerror = alone;
    } catch {
      alone();
    }
  });
}

export async function markAtlas(): Promise<THREE.DataTexture> {
  const field = await measured();
  const data = Uint16Array.from(field, (value) => THREE.DataUtils.toHalfFloat(value));
  const texture = new THREE.DataTexture(data, SIDE * 3, SIDE * 2, THREE.RGFormat, THREE.HalfFloatType);
  texture.minFilter = THREE.LinearFilter;
  texture.magFilter = THREE.LinearFilter;
  texture.needsUpdate = true;
  return texture;
}
