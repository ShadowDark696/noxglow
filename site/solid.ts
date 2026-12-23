import * as THREE from "three";

export type Loop = THREE.Vector2[];

export interface Outline {
  edge: Loop;
  holes: Loop[];
}

export interface Cut {
  top: number;
  bottom: number;
  bevel: number;
  steps: number;
  closed: boolean;
}

interface Corner {
  at: THREE.Vector2;
  push: THREE.Vector2;
  before: THREE.Vector2;
  after: THREE.Vector2;
}

const CREASE = Math.cos(0.6);

export function tidy(loop: Loop): Loop {
  const kept = loop.filter((point, i) => {
    const next = loop[(i + 1) % loop.length];
    return !next || point.distanceToSquared(next) > 1e-7;
  });
  return kept;
}

export function wound(loop: Loop, positive: boolean): Loop {
  return THREE.ShapeUtils.area(loop) > 0 === positive ? loop : [...loop].reverse();
}

export function within(point: THREE.Vector2, loop: Loop): boolean {
  let inside = false;
  for (let i = 0, j = loop.length - 1; i < loop.length; j = i, i += 1) {
    const a = loop[i]!;
    const b = loop[j]!;
    if (a.y > point.y !== b.y > point.y && point.x < ((b.x - a.x) * (point.y - a.y)) / (b.y - a.y) + a.x)
      inside = !inside;
  }
  return inside;
}

function corners(loop: Loop): Corner[] {
  const sides = loop.map((point, i) => {
    const next = loop[(i + 1) % loop.length]!;
    return new THREE.Vector2(next.y - point.y, point.x - next.x).normalize();
  });
  return loop.map((at, i) => {
    const into = sides[(i + loop.length - 1) % loop.length]!;
    const out = sides[i]!;
    const middle = into.clone().add(out).normalize();
    const push = middle.clone().multiplyScalar(1 / Math.max(middle.dot(out), 0.55));
    const sharp = into.dot(out) < CREASE;
    return { at, push, before: sharp ? into : middle, after: sharp ? out : middle };
  });
}

function profile({ top, bottom, bevel, steps, closed }: Cut): [number, number, number, number][] {
  const rings: [number, number, number, number][] = [];
  for (let i = 0; i <= steps; i += 1) {
    const angle = (i / steps) * (Math.PI / 2);
    rings.push([
      bevel * (1 - Math.sin(angle)),
      top - bevel * (1 - Math.cos(angle)),
      Math.sin(angle),
      Math.cos(angle),
    ]);
  }
  if (!closed) return [...rings, [0, bottom, 1, 0]];
  const back = rings.map(([inset, z, side, up]): [number, number, number, number] => [
    inset,
    bottom + top - z,
    side,
    -up,
  ]);
  return [...rings, ...back.reverse()];
}

export function carve(outlines: Outline[], cut: Cut): THREE.BufferGeometry {
  const spots: number[] = [];
  const normals: number[] = [];
  const faces: number[] = [];
  const rings = profile(cut);
  const wall = (loop: Loop): void => {
    const all = corners(loop);
    for (const [i, start] of all.entries()) {
      const finish = all[(i + 1) % all.length]!;
      const first = spots.length / 3;
      for (const [inset, z, side, up] of rings) {
        for (const [corner, facing] of [
          [start, start.after],
          [finish, finish.before],
        ] as const) {
          spots.push(corner.at.x - corner.push.x * inset, corner.at.y - corner.push.y * inset, z);
          normals.push(facing.x * side, facing.y * side, up);
        }
      }
      for (let ring = 0; ring < rings.length - 1; ring += 1) {
        const a = first + ring * 2;
        faces.push(a, a + 2, a + 1, a + 1, a + 2, a + 3);
      }
    }
  };
  const lid = (edge: Loop, holes: Loop[], z: number, up: number): void => {
    const shrink = (loop: Loop): Loop =>
      corners(loop).map(({ at, push }) => at.clone().addScaledVector(push, -cut.bevel));
    const flat = [edge, ...holes].map(shrink);
    const first = spots.length / 3;
    for (const point of flat.flat()) {
      spots.push(point.x, point.y, z);
      normals.push(0, 0, up);
    }
    for (const [a = 0, b = 0, c = 0] of THREE.ShapeUtils.triangulateShape(flat[0] ?? [], flat.slice(1)))
      faces.push(first + a, first + (up > 0 ? b : c), first + (up > 0 ? c : b));
  };
  for (const { edge, holes } of outlines) {
    const outer = wound(edge, true);
    const inner = holes.map((hole) => wound(hole, false));
    for (const loop of [outer, ...inner]) wall(loop);
    lid(outer, inner, cut.top, 1);
    if (cut.closed) lid(outer, inner, cut.bottom, -1);
  }
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute(spots, 3));
  geometry.setAttribute("normal", new THREE.Float32BufferAttribute(normals, 3));
  geometry.setIndex(faces);
  return geometry;
}
