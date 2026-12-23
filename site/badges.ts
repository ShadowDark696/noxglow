import * as THREE from "three";
import { SVGLoader } from "three/examples/jsm/loaders/SVGLoader.js";
import marks from "./marks.json";
import { BADGE_FRAGMENT, BADGE_VERTEX } from "./shaders";
import { carve, tidy, within } from "./solid";
import type { Loop, Outline } from "./solid";
import type { Spot } from "./world";

const HALF = 0.17;

type Tone = readonly [number, number, number];

interface Look {
  glow: Tone;
  tint: Tone;
  deep: Tone;
  ink: Tone;
}

const LOOKS: Look[] = [
  { glow: [0.42, 1, 0.36], tint: [0.01, 0.62, 0.13], deep: [0, 0.1, 0.035], ink: [0.004, 0.012, 0.008] },
  { glow: [1, 0.42, 0.4], tint: [0.96, 0.025, 0.085], deep: [0.2, 0, 0.03], ink: [0.94, 0.92, 0.92] },
  { glow: [1, 0.3, 0.16], tint: [0.9, 0.004, 0.012], deep: [0.15, 0, 0.004], ink: [0.94, 0.92, 0.92] },
  { glow: [1, 0.66, 0.16], tint: [1, 0.13, 0.002], deep: [0.28, 0.012, 0], ink: [0.95, 0.93, 0.91] },
  { glow: [0.45, 1, 0.98], tint: [0.008, 0.5, 0.62], deep: [0, 0.045, 0.11], ink: [0.95, 0.96, 0.97] },
  { glow: [1, 0.92, 0.84], tint: [0.1, 0.1, 0.14], deep: [0.004, 0.004, 0.01], ink: [1, 0.13, 0.008] },
];

const reader = new SVGLoader();

function loops(path: string, detail: number, fit = 1): Loop[] {
  const [drawn] = reader.parse(`<svg xmlns="http://www.w3.org/2000/svg"><path d="${path}"/></svg>`).paths;
  return (drawn?.subPaths ?? [])
    .map((part) =>
      tidy(
        part
          .getPoints(detail)
          .map(({ x, y }) => new THREE.Vector2(((x - 12) / 12) * fit, ((12 - y) / 12) * fit)),
      ),
    )
    .filter((loop) => loop.length > 2);
}

function nest(all: Loop[], start: number): Outline[] {
  const depth = all.map(
    (loop) => all.filter((other) => other !== loop && within(loop[0] ?? new THREE.Vector2(), other)).length,
  );
  return all.flatMap((edge, i) => {
    const level = depth[i] ?? 0;
    if (level < start || (level - start) % 2 !== 0) return [];
    const holes = all.filter((hole, j) => depth[j] === level + 1 && within(hole[0]!, edge));
    return [{ edge, holes }];
  });
}

function shapes(slot: number): { body: Outline[]; emblem: Outline[] } {
  const { path, cut, fit } = marks[slot]!;
  const plain = (all: Loop[]): Outline[] => nest(all, 0).map(({ edge }) => ({ edge, holes: [] }));
  if (cut) return { body: plain(loops(path, 14)), emblem: nest(loops(cut, 10), 0) };
  if (fit) return { body: plain(loops(marks[1]!.path, 10)), emblem: nest(loops(path, 5, fit), 0) };
  const all = loops(path, 18);
  return { body: plain(all), emblem: nest(all, 1) };
}

function pause(): Promise<void> {
  return new Promise((done) => setTimeout(done, 24));
}

export class Badges {
  readonly scene = new THREE.Scene();
  private readonly groups: THREE.Group[] = [];

  constructor(private readonly shared: Record<string, THREE.IUniform>) {}

  async build(): Promise<void> {
    for (const [slot, look] of LOOKS.entries()) {
      await pause();
      const { body, emblem } = shapes(slot);
      const thin = slot === 4;
      const group = new THREE.Group();
      const make = (geometry: THREE.BufferGeometry, inlay: number): void => {
        const tones = Object.fromEntries(
          Object.entries(look).map(([name, tone]) => [
            `u${name[0]?.toUpperCase()}${name.slice(1)}`,
            { value: new THREE.Vector3(...(tone as Tone)) },
          ]),
        );
        const material = new THREE.ShaderMaterial({
          vertexShader: BADGE_VERTEX,
          fragmentShader: BADGE_FRAGMENT,
          defines: { INLAY: inlay },
          uniforms: {
            ...this.shared,
            ...tones,
            uSlot: { value: slot },
            uClear: { value: slot === 5 ? 0.8 : 0.03 },
            uHalf: { value: HALF },
          },
        });
        const mesh = new THREE.Mesh(geometry, material);
        mesh.frustumCulled = false;
        group.add(mesh);
      };
      make(carve(body, { top: HALF, bottom: -HALF, bevel: 0.11, steps: 9, closed: true }), 0);
      const lift = thin ? 0.035 : 0.06;
      make(
        carve(emblem, {
          top: HALF + lift,
          bottom: HALF - 0.02,
          bevel: thin ? 0.01 : 0.028,
          steps: thin ? 2 : 5,
          closed: false,
        }),
        1,
      );
      group.visible = false;
      this.groups.push(group);
      this.scene.add(group);
    }
  }

  update(drops: Spot[], at: THREE.Vector3, grown: number, time: number, pointer: THREE.Vector2): void {
    for (const [slot, group] of this.groups.entries()) {
      const drop = drops[slot];
      if (!drop) continue;
      const late = Math.min(Math.max(grown * 1.35 - (slot % 3) * 0.12, 0), 1);
      const back = late - 1;
      const size = 1 + 2.1 * back ** 3 + 1.1 * back ** 2;
      group.visible = late > 0;
      group.position.set(at.x + drop.x, at.y + drop.y, at.z + drop.z);
      group.rotation.set(
        Math.sin(time * 0.47 + slot * 2.7) * 0.16 - pointer.y * 0.32,
        Math.sin(time * 0.6 + slot * 1.9) * 0.42 + pointer.x * 0.45 + (1 - late) * -2.2,
        0,
      );
      group.scale.setScalar(Math.max(drop.r * 1.16 * size, 0.001));
    }
  }
}
