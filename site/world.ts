import * as THREE from "three";
import {
  CARD_FRAGMENT,
  COPY_FRAGMENT,
  DUST_FRAGMENT,
  DUST_VERTEX,
  HALO_FRAGMENT,
  LETTER_FRAGMENT,
  METAL_FRAGMENT,
  PLANE_VERTEX,
  SCREEN_FRAGMENT,
  SCREEN_VERTEX,
} from "./shaders";

export const DESIGNS = [
  ["albums", "Albums"],
  ["albums-dark", "Albums dark"],
  ["arc", "Arc"],
  ["pearl", "Pearl"],
  ["dial", "Dial"],
  ["studio", "Studio"],
  ["spotlight", "Spotlight"],
  ["vision", "Vision"],
  ["tile", "Tile"],
  ["showcase", "Showcase"],
  ["pocket", "Pocket"],
  ["stage", "Stage"],
] as const;

const LYRIC =
  "Lights come up across the water every edge begins to hum hold the color let it carry till the morning overcomes we were always meant to glow louder than the quiet below";
const GAP = 1.75;
const FONT = 256;

const tone = (r: number, g: number, b: number): THREE.Vector3 => new THREE.Vector3(r, g, b);
const EMBER = [tone(0.95, 0.17, 0.035), tone(0.09, 0.11, 0.62)] as const;
const STEEL = tone(1, 1, 1);
const NIGHT = tone(0.1, 0.13, 0.42);
const PALETTE = [
  EMBER,
  EMBER,
  [tone(0.02, 0.34, 0.62), tone(0.12, 0.08, 0.7)],
  [tone(0.5, 0.45, 0.43), tone(0.26, 0.3, 0.4)],
  [tone(0.06, 0.1, 0.85), tone(0.5, 0.05, 0.22)],
  EMBER,
  EMBER,
] as const;

export interface Moment {
  s: number;
  time: number;
  beat: number;
  intro: number;
  pointer: THREE.Vector2;
  pixel: number;
}

export interface View {
  w: number;
  h: number;
  narrow: boolean;
}

export interface Spot {
  x: number;
  y: number;
  z: number;
  r: number;
}

interface Glyph {
  texture: THREE.Texture;
  w: number;
  h: number;
  base: number;
  advance: number;
}

interface Letter {
  mesh: THREE.Mesh<THREE.PlaneGeometry, THREE.ShaderMaterial>;
  glyph: Glyph;
  order: number;
}

export function ramp(from: number, to: number, value: number): number {
  const t = Math.min(Math.max((value - from) / (to - from), 0), 1);
  return t * t * (3 - 2 * t);
}

export function span(a: number, b: number, c: number, d: number, value: number): number {
  return ramp(a, b, value) * (1 - ramp(c, d, value));
}

export function lerp(a: number, b: number, t: number): number {
  return a + (b - a) * t;
}

function glyph(text: string, font: string): Glyph {
  const canvas = document.createElement("canvas");
  const pen = canvas.getContext("2d");
  if (!pen) throw new Error("canvas");
  pen.font = font;
  const size = pen.measureText(text);
  const pad = FONT * 0.14;
  const up = size.actualBoundingBoxAscent + pad;
  const down = size.actualBoundingBoxDescent + pad;
  canvas.width = Math.ceil(size.width + pad * 2);
  canvas.height = Math.ceil(up + down);
  pen.font = font;
  pen.fillStyle = "#fff";
  pen.fillText(text, pad, up);
  const texture = new THREE.CanvasTexture(canvas);
  texture.anisotropy = 8;
  return {
    texture,
    w: canvas.width / FONT,
    h: canvas.height / FONT,
    base: down / FONT,
    advance: size.width / FONT,
  };
}

function letterMaterial(texture: THREE.Texture, lit: number[], dim: number[]): THREE.ShaderMaterial {
  return new THREE.ShaderMaterial({
    vertexShader: PLANE_VERTEX,
    fragmentShader: LETTER_FRAGMENT,
    transparent: true,
    depthWrite: false,
    uniforms: {
      uMap: { value: texture },
      uAlpha: { value: 1 },
      uFill: { value: 1 },
      uLit: { value: new THREE.Vector3(...lit) },
      uDim: { value: new THREE.Vector3(...dim) },
      uLamp: { value: new THREE.Vector4(0, 0, 0, 0) },
    },
  });
}

function set(material: THREE.ShaderMaterial, name: string, value: number): void {
  const uniform = material.uniforms[name];
  if (uniform) uniform.value = value;
}

function vector(material: THREE.ShaderMaterial, name: string): THREE.Vector4 {
  return material.uniforms[name]?.value as THREE.Vector4;
}

export class World {
  readonly scene = new THREE.Scene();
  readonly backdrop = new THREE.Scene();
  readonly screenBox = new THREE.Vector2(5.9, 3.32);
  readonly screenAt = new THREE.Vector3();
  readonly moon: Spot = { x: 0, y: 0, z: 0, r: 0.6 };
  readonly drops: Spot[] = Array.from({ length: 6 }, () => ({ x: 0, y: 0, z: 0, r: 0 }));
  readonly prints: THREE.Texture[] = [];
  front = 0;
  private view: View = { w: 9.8, h: 5.5, narrow: false };
  private readonly unit = new THREE.PlaneGeometry(1, 1);
  private readonly metal: THREE.ShaderMaterial;
  private readonly hero = new THREE.Group();
  private readonly letters: Letter[] = [];
  private readonly hole: number;
  private readonly rise: number;
  private readonly display = new THREE.Group();
  private readonly picture: THREE.ShaderMaterial;
  private readonly mirror: THREE.ShaderMaterial;
  private readonly halo: THREE.ShaderMaterial;
  private readonly panels: THREE.Mesh[] = [];
  private readonly tunnel = new THREE.Group();
  private readonly words: Letter[] = [];
  private readonly helix = new THREE.Group();
  private readonly cards: THREE.Mesh<THREE.BufferGeometry, THREE.ShaderMaterial>[] = [];
  private readonly dust: THREE.Points<THREE.BufferGeometry, THREE.ShaderMaterial>;
  private readonly price = new THREE.Group();
  private readonly dollar: Letter;
  private readonly rows: Letter[] = [];

  constructor(
    readonly video: HTMLVideoElement,
    wall: THREE.Texture,
    light: boolean,
  ) {
    const loader = new THREE.TextureLoader();
    const picture = (url: string): THREE.Texture => {
      const texture = loader.load(url);
      texture.colorSpace = THREE.SRGBColorSpace;
      texture.anisotropy = 8;
      this.prints.push(texture);
      return texture;
    };

    this.metal = new THREE.ShaderMaterial({
      vertexShader: SCREEN_VERTEX,
      fragmentShader: METAL_FRAGMENT,
      depthTest: false,
      depthWrite: false,
      uniforms: {
        uAspect: { value: 1.7 },
        uTime: { value: 0 },
        uTravel: { value: 0 },
        uGain: { value: 1 },
        uFlood: { value: 0 },
        uBeat: { value: 0 },
        uWarm: { value: new THREE.Vector3(0.95, 0.17, 0.035) },
        uCool: { value: new THREE.Vector3(0.09, 0.11, 0.62) },
        uSteel: { value: new THREE.Vector3(1, 1, 1) },
        uFloodTone: { value: new THREE.Vector3(0.93, 0.13, 0.022) },
        uPointer: { value: new THREE.Vector2() },
      },
    });
    const sky = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), this.metal);
    sky.frustumCulled = false;
    this.backdrop.add(sky);
    const plate = new THREE.Mesh(
      sky.geometry,
      new THREE.ShaderMaterial({
        vertexShader: SCREEN_VERTEX,
        fragmentShader: COPY_FRAGMENT,
        depthTest: false,
        depthWrite: false,
        uniforms: { uMap: { value: wall } },
      }),
    );
    plate.frustumCulled = false;
    plate.renderOrder = -10;
    this.scene.add(plate);

    const serif = `${FONT}px Gloock`;
    for (const [order, text] of [..."Nxglow"].entries()) {
      const shape = glyph(text, serif);
      const mesh = new THREE.Mesh(this.unit, letterMaterial(shape.texture, [0.74, 0.7, 0.68], [0, 0, 0]));
      this.letters.push({ mesh, glyph: shape, order });
      this.hero.add(mesh);
    }
    const pen = document.createElement("canvas").getContext("2d");
    if (!pen) throw new Error("canvas");
    pen.font = serif;
    this.hole = (pen.measureText("o").width / FONT) * 1.24;
    this.rise = pen.measureText("x").actualBoundingBoxAscent / FONT;
    this.scene.add(this.hero);

    const film = new THREE.VideoTexture(video);
    film.colorSpace = THREE.SRGBColorSpace;
    const shared = { uMap: { value: film }, uBox: { value: this.screenBox } };
    const panel = (mirrored: number): THREE.ShaderMaterial =>
      new THREE.ShaderMaterial({
        vertexShader: PLANE_VERTEX,
        fragmentShader: SCREEN_FRAGMENT,
        transparent: true,
        depthWrite: false,
        uniforms: { ...shared, uAlpha: { value: 0 }, uMirror: { value: mirrored }, uBeat: { value: 0 } },
      });
    this.picture = panel(0);
    this.mirror = panel(1);
    this.halo = new THREE.ShaderMaterial({
      vertexShader: PLANE_VERTEX,
      fragmentShader: HALO_FRAGMENT,
      transparent: true,
      depthWrite: false,
      blending: THREE.CustomBlending,
      blendSrc: THREE.OneFactor,
      blendDst: THREE.OneFactor,
      uniforms: {
        uBox: shared.uBox,
        uPlane: { value: new THREE.Vector2(1, 1) },
        uTime: { value: 0 },
        uBeat: { value: 0 },
        uAlpha: { value: 0 },
      },
    });
    for (const [order, material] of [this.halo, this.picture, this.mirror].entries()) {
      const mesh = new THREE.Mesh(this.unit, material);
      mesh.renderOrder = order;
      this.panels.push(mesh);
      this.display.add(mesh);
    }
    this.scene.add(this.display);

    for (const [order, text] of LYRIC.split(" ").entries()) {
      const shape = glyph(text, serif);
      const mesh = new THREE.Mesh(
        this.unit,
        letterMaterial(shape.texture, [0.95, 0.88, 0.84], [0.035, 0.05, 0.16]),
      );
      this.words.push({ mesh, glyph: shape, order });
      this.tunnel.add(mesh);
    }
    this.scene.add(this.tunnel);

    for (const [index, [file]] of DESIGNS.entries()) {
      const box = new THREE.Vector2(2.4, 1.8);
      const geometry = new THREE.PlaneGeometry(box.x, box.y, 24, 1);
      const spots = geometry.getAttribute("position");
      for (let i = 0; i < spots.count; i++) spots.setZ(i, -((spots.getX(i) / 1.75) ** 2) * 0.42);
      geometry.computeVertexNormals();
      const mesh = new THREE.Mesh(
        geometry,
        new THREE.ShaderMaterial({
          vertexShader: PLANE_VERTEX,
          fragmentShader: CARD_FRAGMENT,
          transparent: true,
          side: THREE.DoubleSide,
          uniforms: {
            uMap: { value: picture(`./players/${file}.webp`) },
            uBox: { value: box },
            uAlpha: { value: 0 },
            uFront: { value: 0 },
          },
        }),
      );
      mesh.userData["index"] = index;
      this.cards.push(mesh);
      this.helix.add(mesh);
    }
    this.scene.add(this.helix);

    this.dust = this.createDust(picture("./cover.webp"), light ? 150 : 256);
    this.scene.add(this.dust);

    const money = glyph("$", serif);
    this.dollar = {
      mesh: new THREE.Mesh(this.unit, letterMaterial(money.texture, [0.012, 0.006, 0.008], [0, 0, 0])),
      glyph: money,
      order: 0,
    };
    const free = glyph("free free free free free free ", serif);
    for (let order = 0; order < 4; order++) {
      const mesh = new THREE.Mesh(
        this.unit,
        letterMaterial(free.texture, order % 2 ? [0.62, 0.05, 0.012] : [1, 0.3, 0.07], [0, 0, 0]),
      );
      mesh.renderOrder = -2;
      this.rows.push({ mesh, glyph: free, order });
      this.price.add(mesh);
    }
    this.price.add(this.dollar.mesh);
    this.scene.add(this.price);
  }

  private createDust(
    map: THREE.Texture,
    side: number,
  ): THREE.Points<THREE.BufferGeometry, THREE.ShaderMaterial> {
    const count = side * side;
    const place = new Float32Array(count * 3);
    const uv = new Float32Array(count * 2);
    const seed = new Float32Array(count * 4);
    for (let i = 0; i < count; i++) {
      const u = ((i % side) + 0.5) / side;
      const v = (Math.floor(i / side) + 0.5) / side;
      place.set([(u - 0.5) * 2.7, (v - 0.5) * 2.7, 0], i * 3);
      uv.set([u, v], i * 2);
      seed.set([Math.random(), Math.random(), Math.random(), Math.random()], i * 4);
    }
    const geometry = new THREE.BufferGeometry();
    geometry.setAttribute("position", new THREE.BufferAttribute(place, 3));
    geometry.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
    geometry.setAttribute("aSeed", new THREE.BufferAttribute(seed, 4));
    const material = new THREE.ShaderMaterial({
      vertexShader: DUST_VERTEX,
      fragmentShader: DUST_FRAGMENT,
      transparent: true,
      depthWrite: false,
      depthTest: false,
      blending: THREE.CustomBlending,
      blendSrc: THREE.OneFactor,
      blendDst: THREE.OneFactor,
      uniforms: {
        uMap: { value: map },
        uMorph: { value: 0 },
        uTime: { value: 0 },
        uPixel: { value: 1 },
        uBeat: { value: 0 },
        uSize: { value: (2.7 / side) * 1.25 },
        uAlpha: { value: 0 },
      },
    });
    const points = new THREE.Points(geometry, material);
    points.frustumCulled = false;
    return points;
  }

  resize(view: View): void {
    this.view = view;
    const wide = view.narrow ? view.w * 0.84 : Math.min(view.w * 0.6, 5);
    this.screenBox.set(wide, wide / 1.7778);
    set(this.metal, "uAspect", view.w / view.h);
    const plane = [this.screenBox.x + 2.8, this.screenBox.y + 2.8] as const;
    (this.halo.uniforms["uPlane"]?.value as THREE.Vector2).set(...plane);
    this.panels[0]?.scale.set(plane[0], plane[1], 1);
    this.panels[1]?.scale.set(this.screenBox.x, this.screenBox.y, 1);
    this.panels[2]?.scale.set(this.screenBox.x, this.screenBox.y, 1);
    this.panels[2]?.position.set(0, -this.screenBox.y - 0.24, 0);
  }

  focus(chapter: "tunnel" | "helix" | "galaxy" | "price" | "final"): THREE.Vector3 {
    const { w, narrow } = this.view;
    if (narrow) {
      const height = { tunnel: 0.95, helix: 0.85, galaxy: 0.95, price: 0.95, final: 1.35 }[chapter];
      return new THREE.Vector3(0, height, 0);
    }
    const across = { tunnel: 0.14, helix: 0.17, galaxy: 0.12, price: 0.02, final: 0.2 }[chapter];
    const height = { tunnel: 0.35, helix: 0.1, galaxy: 0.1, price: 0.45, final: 0.15 }[chapter];
    return new THREE.Vector3(w * across, height, 0);
  }

  letterAt(ray: THREE.Raycaster): number {
    const hits = ray.intersectObjects(this.hero.children, false);
    const away = ({ object, point }: THREE.Intersection): number => Math.abs(object.position.x - point.x);
    const [hit] = hits.sort((a, b) => away(a) - away(b));
    return hit ? this.letters.findIndex(({ mesh }) => mesh === hit.object) : -1;
  }

  update(moment: Moment): void {
    const { s, time, beat, pointer } = moment;
    const { metal } = this;
    set(metal, "uTime", time);
    set(metal, "uTravel", s);
    set(metal, "uBeat", beat);
    set(metal, "uFlood", span(4.62, 5.0, 5.64, 5.98, s));
    const calm = lerp(0.62, 0.4, span(0.55, 0.95, 5.7, 6.0, s));
    this.tint(s);
    (metal.uniforms["uSteel"]?.value as THREE.Vector3).lerpVectors(
      STEEL,
      NIGHT,
      span(3.66, 3.96, 4.7, 4.95, s),
    );
    set(metal, "uGain", calm + 0.12 * span(1.75, 2.0, 4.5, 4.7, s));
    (metal.uniforms["uPointer"]?.value as THREE.Vector2).copy(pointer);
    this.updateHero(moment);
    this.updateScreen(moment);
    this.updateTunnel(moment);
    this.updateHelix(moment);
    this.updateGalaxy(moment);
    this.updatePrice(moment);
  }

  private tint(s: number): void {
    const at = Math.min(Math.max(s + 0.14, 0), PALETTE.length - 1);
    const index = Math.min(Math.floor(at), PALETTE.length - 2);
    const mix = ramp(0, 0.34, at - index - 0.66);
    const [warm, cool] = PALETTE[index] ?? PALETTE[0]!;
    const [nextWarm, nextCool] = PALETTE[index + 1] ?? PALETTE[0]!;
    (this.metal.uniforms["uWarm"]?.value as THREE.Vector3).lerpVectors(warm, nextWarm, mix);
    (this.metal.uniforms["uCool"]?.value as THREE.Vector3).lerpVectors(cool, nextCool, mix);
  }

  private updateHero({ s, time, beat, intro }: Moment): void {
    this.hero.visible = s < 0.98;
    const { w, narrow } = this.view;
    const total = this.letters.reduce((sum, { glyph: shape }) => sum + shape.advance, this.hole);
    const size = Math.min((w * (narrow ? 0.92 : 0.84)) / total, 2.75);
    const line = narrow ? 0.45 : -0.1;
    const spread = ramp(0.08, 0.9, s);
    let pen = (-total * size) / 2;
    const lamp = 0.55 * intro + 0.5 * beat;
    for (const { mesh, glyph: shape, order } of this.letters) {
      if (order === 1) {
        this.moon.x = pen + (this.hole * size) / 2;
        this.moon.y = line + (this.rise * size) / 2;
        this.moon.r = (this.rise * size) / 2 + size * 0.065;
        pen += this.hole * size;
      }
      const middle = pen + (shape.advance * size) / 2;
      const away = middle - this.moon.x;
      const enter = ramp(0.12 + order * 0.07, 0.62 + order * 0.07, intro);
      const bob = Math.sin(time * 0.6 + order * 1.3) * 0.012 * size;
      mesh.position.set(
        middle + away * spread * 1.5,
        line - shape.base * size + (shape.h * size) / 2 + bob - (1 - enter) * 0.5,
        spread * (1.5 + (order % 3) * 1.4) - (1 - enter) * 1.2,
      );
      mesh.rotation.set(
        spread * 0.4 * ((order % 2) - 0.5),
        Math.sign(away) * -spread * 0.9,
        spread * away * 0.05,
      );
      mesh.scale.set(shape.w * size, shape.h * size, 1);
      set(mesh.material, "uAlpha", enter * (1 - ramp(0.45, 0.9, s)));
      vector(mesh.material, "uLamp").set(this.moon.x, this.moon.y, 0, lamp);
      pen += shape.advance * size;
    }
  }

  private updateScreen({ s, time, beat, pointer }: Moment): void {
    const { display } = this;
    display.visible = s > 0.45 && s < 2.02;
    if (!display.visible) return;
    const enter = ramp(0.58, 1.0, s);
    const leave = ramp(1.62, 1.98, s);
    const rest = this.view.narrow ? 0.95 : 0.62;
    display.position.set(0, lerp(lerp(0.1, rest, enter), 0, leave), lerp(-5, 0, enter) + leave * leave * 8.7);
    display.rotation.set(
      lerp(-0.95, 0, enter) - pointer.y * 0.09 * (1 - leave),
      (pointer.x * 0.2 + Math.sin(time * 0.3) * 0.05) * (1 - leave) + lerp(0.5, 0, enter),
      lerp(-0.16, 0, enter),
    );
    this.screenAt.copy(display.position);
    const alpha = ramp(0.62, 0.84, s) * (1 - ramp(1.88, 1.99, s));
    for (const material of [this.picture, this.mirror, this.halo]) {
      set(material, "uAlpha", material === this.mirror ? alpha * (1 - leave) : alpha);
      set(material, "uBeat", beat);
      set(material, "uTime", time);
    }
  }

  get screenTilt(): THREE.Euler {
    return this.display.rotation;
  }

  private updateTunnel({ s, time, beat }: Moment): void {
    const { tunnel, view } = this;
    tunnel.visible = s > 1.7 && s < 3.02;
    if (!tunnel.visible) return;
    const alpha = span(1.72, 2.0, 2.68, 2.98, s);
    const focus = this.focus("tunnel");
    tunnel.position.set(focus.x, focus.y, 0);
    const depth = this.words.length * GAP;
    const travel = (s - 1.7) * 36 + time * 0.95;
    for (const { mesh, glyph: shape, order } of this.words) {
      const z = 4 - ((((order * GAP - travel) % depth) + depth) % depth);
      const angle = lerp(-1.15, 3.0, (order * 0.618) % 1);
      const radius = (view.narrow ? 0.75 : 1.55) + ((order * 0.37) % 1) * (view.narrow ? 0.5 : 0.75);
      const size = view.narrow ? 0.42 : 0.72;
      mesh.position.set(
        Math.cos(angle) * radius - (focus.x * z) / 9,
        Math.sin(angle) * radius * (view.narrow ? 1.5 : 0.86) - (focus.y * z) / 9,
        z,
      );
      mesh.rotation.z = Math.cos(angle) * -0.06;
      mesh.scale.set(shape.w * size, shape.h * size, 1);
      mesh.renderOrder = Math.round(z);
      set(mesh.material, "uAlpha", alpha * ramp(-30, -11, z) * (1 - ramp(2.1, 3.5, z)));
      set(mesh.material, "uFill", ramp(-6.5, -2.2, z));
      vector(mesh.material, "uLamp").set(focus.x, focus.y, 0, 0.3 + beat * 0.6);
    }
  }

  private updateHelix({ s, time, pointer }: Moment): void {
    const { helix, view } = this;
    helix.visible = s > 2.68 && s < 4.02;
    if (!helix.visible) return;
    const alpha = span(2.72, 2.96, 3.72, 3.96, s);
    const enter = ramp(2.7, 3.02, s);
    const leave = ramp(3.68, 3.98, s);
    const raw = Math.min(Math.max((s - 2.98) / 0.65, 0), 1) * (DESIGNS.length - 1);
    const near = Math.round(raw);
    const pull = raw - near;
    const front = near + Math.sign(pull) * Math.pow(Math.abs(pull) * 2, 2.2) * 0.5;
    this.front = near;
    const focus = this.focus("helix");
    const scale = view.narrow ? 0.66 : 1;
    helix.position.set(focus.x, focus.y + (1 - enter) * -3 + leave * 3.4, 0);
    helix.scale.setScalar(scale);
    helix.rotation.set(0.05 - pointer.y * 0.05, pointer.x * 0.16 + (1 - enter) * -2.4 + leave * 2.2, 0.06);
    for (const [index, mesh] of this.cards.entries()) {
      const step = index - front;
      const angle = step * 1.02;
      mesh.position.set(
        Math.sin(angle) * 2.15,
        step * -0.66 + Math.sin(time * 0.7 + index) * 0.025,
        Math.cos(angle) * 2.0 - 0.4,
      );
      mesh.rotation.y = angle;
      const chosen = Math.max(0, 1 - Math.abs(step) * 1.4);
      set(mesh.material, "uFront", chosen);
      set(mesh.material, "uAlpha", alpha * (1 - ramp(2.7, 4.4, Math.abs(step))));
      mesh.scale.setScalar(0.9 + 0.16 * chosen);
    }
  }

  private updateGalaxy({ s, time, beat, pixel, pointer }: Moment): void {
    const { dust, view } = this;
    const focus = this.focus("galaxy");
    for (const [index, drop] of this.drops.entries()) {
      const column = index % 2;
      const row = Math.floor(index / 2);
      if (view.narrow) {
        const short = ramp(0.47, 0.59, view.w / view.h);
        drop.x = (column ? 0.5 : -0.5) * view.w * 0.5;
        drop.y = lerp(0.83, 0.79, short) - row * lerp(1.08, 0.83, short);
        drop.r = lerp(0.27, 0.205, short);
      } else {
        const angle = ((index + 0.5) / 6) * Math.PI * 2;
        drop.x = Math.cos(angle) * 2.2;
        drop.y = Math.sin(angle) * 1.52 + 0.12;
        drop.r = 0.45;
      }
      drop.x += Math.sin(time * 0.5 + index * 1.7) * 0.06;
      drop.y += Math.cos(time * 0.42 + index * 2.1) * 0.07;
      drop.z = 0.5 + Math.sin(time * 0.35 + index) * 0.2;
      drop.r *= 1 + beat * 0.08;
    }
    dust.visible = s > 3.68 && s < 4.98;
    if (!dust.visible) return;
    const scale = view.narrow ? 0.62 : 1;
    dust.position.set(focus.x, focus.y, lerp(-2.4, 0, ramp(3.7, 4.0, s)));
    dust.scale.setScalar(scale);
    dust.rotation.set(-pointer.y * 0.12, pointer.x * 0.22, 0);
    const { material } = dust;
    set(material, "uMorph", ramp(3.9, 4.34, s));
    set(material, "uTime", time);
    set(material, "uBeat", beat);
    set(material, "uPixel", pixel * scale);
    set(material, "uAlpha", span(3.7, 3.92, 4.66, 4.92, s));
  }

  private updatePrice({ s, time }: Moment): void {
    const { price, view } = this;
    price.visible = s > 4.68 && s < 5.98;
    if (!price.visible) return;
    const alpha = span(4.8, 5.0, 5.62, 5.84, s);
    const focus = this.focus("price");
    const size = view.narrow ? 1.6 : 3.5;
    const { mesh, glyph: shape } = this.dollar;
    mesh.position.set(
      focus.x - size * 0.43 - (1 - ramp(4.78, 5.05, s)) * 2,
      focus.y - size * 0.36 - shape.base * size + (shape.h * size) / 2,
      0,
    );
    mesh.scale.set(shape.w * size, shape.h * size, 1);
    set(mesh.material, "uAlpha", alpha);
    for (const { mesh: row, glyph: words, order } of this.rows) {
      const tall = view.narrow ? 0.95 : 1.25;
      const loop = (words.advance / 6) * tall;
      const drift = (((time * 0.16 + s * 2.4) * (order % 2 ? 1 : -1)) % loop) + loop * 0.5;
      row.position.set(drift, 1.95 - order * tall * 0.94, -1.6);
      row.scale.set(words.w * tall, words.h * tall, 1);
      set(row.material, "uAlpha", alpha * 0.9);
    }
  }
}
