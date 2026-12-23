import * as THREE from "three";
import { FINAL_FRAGMENT, SCREEN_VERTEX } from "./shaders";
import { markAtlas } from "./atlas";
import type { Badges } from "./badges";
import { World, lerp, ramp, span } from "./world";
import type { Moment, View } from "./world";

const EYE = 9;
const FOV = 34;

const CRESCENT = 0;
const FRAME = 1;
const LENS = 2;
const COLUMN = 3;
const DROPS = 4;
const RING = 5;
const NAMES = ["crescent", "frame", "lens", "column", "drops", "ring"] as const;
const BARE = "bare";
const HERO = passKey(CRESCENT, CRESCENT);
const LOGOS = passKey(DROPS, DROPS);
const SHELF = "shelf";
const CELL = 8;
const BUDGET = 2.3e6;
const ORDER = [
  HERO,
  passKey(CRESCENT, FRAME),
  passKey(FRAME, FRAME),
  passKey(FRAME, LENS),
  passKey(LENS, LENS),
  passKey(LENS, COLUMN),
  passKey(COLUMN, COLUMN),
  passKey(COLUMN, DROPS),
  LOGOS,
  SHELF,
  passKey(DROPS, RING),
  passKey(RING, RING),
  passKey(RING, CRESCENT),
];

function passKey(from: number, to: number): string {
  return `${from}-${to}`;
}

function traits(key: string): Record<string, string | number> {
  const plain = key === BARE || key === SHELF;
  const [from = CRESCENT, to = CRESCENT] = plain ? [] : key.split("-").map(Number);
  const uses = (shape: number): number => Number(from === shape || to === shape);
  return {
    FROM: from,
    TO: to,
    FROM_SHAPE: NAMES[from] ?? NAMES[0],
    TO_SHAPE: NAMES[to] ?? NAMES[0],
    MORPH: Number(from !== to),
    HEAT: uses(CRESCENT),
    DAY: uses(RING),
    BADGES: Number(key === LOGOS || key === SHELF),
    GLASS: Number(!plain),
    CELL,
  };
}

function drawnByProcessor(gl: WebGLRenderingContext | WebGL2RenderingContext): boolean {
  const info = gl.getExtension("WEBGL_debug_renderer_info");
  const name = String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER));
  return /basic render|swiftshader|llvmpipe|softpipe|software/i.test(name);
}

interface Pose {
  s: number;
  shape: number;
  at: THREE.Vector3;
  scale: number;
  phase: number;
  heat: number;
  reach: number;
  halo: number;
}

export class Stage {
  readonly world: World;
  readonly camera = new THREE.PerspectiveCamera(FOV, 1, 0.1, 80);
  private readonly renderer: THREE.WebGLRenderer;
  private readonly target: THREE.WebGLRenderTarget;
  private readonly wall: THREE.WebGLRenderTarget;
  private readonly head: THREE.WebGLRenderTarget;
  private readonly shelf: THREE.WebGLRenderTarget;
  private badges: Badges | undefined;
  private readonly flat = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
  private readonly last = new THREE.Scene();
  private readonly sheet: THREE.Mesh<THREE.PlaneGeometry, THREE.ShaderMaterial>;
  private readonly passes = new Map<string, THREE.ShaderMaterial>();
  private readonly scouts = new Map<string, THREE.ShaderMaterial>();
  private readonly uniforms: Record<string, THREE.IUniform>;
  private wanted = HERO;
  private presence = 1;
  private readonly soft: boolean;
  private readonly ray = new THREE.Raycaster();
  private readonly drops = Array.from({ length: 6 }, () => new THREE.Vector4());
  private view: View = { w: 9.8, h: 5.5, narrow: false };
  private quality = 1;
  private slow = 0;
  private quick = 0;
  private lastFrame = 0;

  constructor(
    canvas: HTMLCanvasElement,
    video: HTMLVideoElement,
    private readonly light: boolean,
  ) {
    this.renderer = new THREE.WebGLRenderer({
      canvas,
      antialias: false,
      powerPreference: "high-performance",
    });
    this.soft = drawnByProcessor(this.renderer.getContext());
    if (this.soft) this.quality = 0.45;
    this.renderer.toneMapping = THREE.NoToneMapping;
    this.renderer.outputColorSpace = THREE.LinearSRGBColorSpace;
    const soft = { type: THREE.HalfFloatType, depthBuffer: false } as const;
    this.wall = new THREE.WebGLRenderTarget(4, 4, soft);
    this.head = new THREE.WebGLRenderTarget(4, 4, {
      ...soft,
      format: THREE.RedFormat,
      minFilter: THREE.NearestFilter,
      magFilter: THREE.NearestFilter,
    });
    this.shelf = new THREE.WebGLRenderTarget(4, 4, {
      type: THREE.HalfFloatType,
      generateMipmaps: true,
      minFilter: THREE.LinearMipmapLinearFilter,
      samples: this.soft ? 0 : 4,
    });
    this.world = new World(video, this.wall.texture, light || this.soft);
    this.target = new THREE.WebGLRenderTarget(4, 4, {
      type: THREE.HalfFloatType,
      generateMipmaps: true,
      minFilter: THREE.LinearMipmapLinearFilter,
      magFilter: THREE.LinearFilter,
      depthTexture: new THREE.DepthTexture(4, 4, THREE.UnsignedIntType),
    });
    this.uniforms = {
      uWorld: { value: this.target.texture },
      uDepth: { value: this.target.depthTexture },
      uSize: { value: new THREE.Vector2() },
      uTime: { value: 0 },
      uBeat: { value: 0 },
      uEye: { value: this.camera.position },
      uProject: { value: new THREE.Matrix4() },
      uUnproject: { value: new THREE.Matrix4() },
      uCenter: { value: new THREE.Vector3() },
      uScale: { value: 1 },
      uBound: { value: 1 },
      uSpin: { value: new THREE.Matrix3() },
      uMix: { value: 0 },
      uPhase: { value: 0 },
      uHeat: { value: 0 },
      uThrow: { value: 1 },
      uHalo: { value: 0 },
      uGhost: { value: 0 },
      uDay: { value: 0 },
      uShade: { value: 0 },
      uTrail: { value: 0 },
      uHead: { value: this.head.texture },
      uBadges: { value: this.shelf.texture },
      uMarks: { value: null },
      uLogos: { value: 0 },
      uVisible: { value: 1 },
      uBox: { value: this.world.screenBox },
      uDrops: { value: this.drops },
      uPointer: { value: new THREE.Vector2() },
      uLods: { value: 3 },
    };
    this.sheet = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), this.material(BARE));
    this.sheet.frustumCulled = false;
    this.last.add(this.sheet);
    this.resize();
  }

  private material(key: string, coarse = 0): THREE.ShaderMaterial {
    return new THREE.ShaderMaterial({
      vertexShader: SCREEN_VERTEX,
      fragmentShader: FINAL_FRAGMENT,
      defines: { ...traits(key), COARSE: coarse },
      uniforms: this.uniforms,
      depthTest: false,
      depthWrite: false,
    });
  }

  private async ready(key: string): Promise<void> {
    const material = this.material(key);
    const scout = key.includes("-") ? this.material(key, 1) : undefined;
    const made = scout ? [material, scout] : [material];
    await Promise.all(
      made.map((each) => this.renderer.compileAsync(new THREE.Mesh(this.sheet.geometry, each), this.flat)),
    );
    if (scout) this.scouts.set(key, scout);
    this.passes.set(key, material);
  }

  async polish(): Promise<void> {
    const heavy = this.wanted === LOGOS || this.wanted === SHELF || this.wanted === BARE;
    await this.ready(heavy ? HERO : this.wanted);
  }

  async open(): Promise<void> {
    await Promise.all([
      this.renderer.compileAsync(this.world.scene, this.camera),
      this.renderer.compileAsync(this.world.backdrop, this.flat),
      this.ready(BARE),
    ]);
  }

  async furnish(): Promise<void> {
    const atlas = Promise.all([markAtlas(), import("./badges")]).then(
      async ([texture, { Badges: Shelf }]) => {
        this.uniforms["uMarks"]!.value = texture;
        this.renderer.initTexture(texture);
        const badges = new Shelf(this.uniforms);
        await badges.build();
        await this.renderer.compileAsync(badges.scene, this.camera);
        this.badges = badges;
      },
    );
    await this.warm();
    const queue = [...ORDER];
    const work = async (): Promise<void> => {
      while (queue.length > 0) {
        const urgent = Math.max(queue.indexOf(this.wanted), 0);
        const [key] = queue.splice(urgent, 1);
        if (!key) return;
        if (this.passes.has(key)) continue;
        if (key === LOGOS || key === SHELF) await atlas;
        await this.ready(key);
      }
    };
    const lanes = this.soft ? 1 : 2;
    await Promise.all(Array.from({ length: lanes }, work));
  }

  private async warm(): Promise<void> {
    for (const print of this.world.prints) {
      const image = print.image as HTMLImageElement | undefined;
      if (!image?.complete) continue;
      await image.decode().catch(() => undefined);
      this.renderer.initTexture(print);
      await new Promise((done) => setTimeout(done, 40));
    }
    this.shelf.setSize(this.target.width, this.target.height);
    this.renderer.initRenderTarget(this.shelf);
  }

  resize(): void {
    const canvas = this.renderer.domElement;
    const w = canvas.clientWidth || innerWidth;
    const h = canvas.clientHeight || innerHeight;
    const sharp = Math.min(devicePixelRatio, this.light ? 1.6 : 1.5, Math.sqrt(BUDGET / (w * h)));
    const ratio = sharp * this.quality;
    this.renderer.setPixelRatio(ratio);
    this.renderer.setSize(w, h, false);
    const size = this.renderer.getDrawingBufferSize(new THREE.Vector2());
    this.target.setSize(size.x, size.y);
    this.wall.setSize(Math.ceil(size.x / 2), Math.ceil(size.y / 2));
    this.head.setSize(Math.ceil(size.x / CELL), Math.ceil(size.y / CELL));
    if (this.shelf.width > 4) this.shelf.setSize(size.x, size.y);
    this.camera.aspect = w / h;
    this.camera.updateProjectionMatrix();
    const tall = 2 * EYE * Math.tan(THREE.MathUtils.degToRad(FOV / 2));
    this.view = { w: tall * this.camera.aspect, h: tall, narrow: w / h < 0.9 };
    this.world.resize(this.view);
    this.uniform("uSize").copy(size);
    this.uniforms["uLods"]!.value = Math.log2(size.y / 100);
  }

  private uniform(name: string): THREE.Vector2 {
    return this.uniforms[name]?.value as THREE.Vector2;
  }

  private poses(): Pose[] {
    const { world, view } = this;
    const { moon } = world;
    const small = view.narrow;
    const spot = new THREE.Vector3(moon.x, moon.y, 0);
    const tunnel = world.focus("tunnel").setZ(0.4);
    const helix = world.focus("helix").setZ(-0.4);
    const galaxy = world.focus("galaxy");
    const price = world.focus("price");
    const final = world.focus("final");
    const ring = small ? 0.6 : 1.36;
    price.x += ring * 0.86;
    const base = { phase: 0, heat: 0, reach: 1.6, halo: 0 };
    return [
      { ...base, s: 0, shape: CRESCENT, at: spot, scale: moon.r, heat: 0.78, reach: 1, halo: 1 },
      { ...base, s: 0.1, shape: CRESCENT, at: spot, scale: moon.r, heat: 0.78, reach: 1, halo: 1 },
      {
        ...base,
        s: 0.56,
        shape: CRESCENT,
        at: new THREE.Vector3(0, small ? 0.8 : 0.35, 1.2),
        scale: small ? 0.72 : 1.35,
        phase: 0.12,
        heat: 0.9,
        halo: 1,
      },
      { ...base, s: 0.98, shape: FRAME, at: world.screenAt, scale: 1, reach: 0.7 },
      { ...base, s: 1.84, shape: FRAME, at: world.screenAt, scale: 1, reach: 0.7 },
      { ...base, s: 2.06, shape: LENS, at: tunnel, scale: small ? 0.62 : 1.12, reach: 3.4 },
      { ...base, s: 2.66, shape: LENS, at: tunnel, scale: small ? 0.62 : 1.12, reach: 3.4 },
      { ...base, s: 2.98, shape: COLUMN, at: helix, scale: small ? 0.7 : 1, reach: 2.4 },
      { ...base, s: 3.66, shape: COLUMN, at: helix, scale: small ? 0.7 : 1, reach: 2.4 },
      { ...base, s: 4.02, shape: DROPS, at: galaxy, scale: 1, reach: 1.5 },
      { ...base, s: 4.66, shape: DROPS, at: galaxy, scale: 1, reach: 1.5 },
      { ...base, s: 4.98, shape: RING, at: price, scale: ring, reach: 1.3 },
      { ...base, s: 5.64, shape: RING, at: price, scale: ring, reach: 1.3 },
      {
        ...base,
        s: 6.0,
        shape: CRESCENT,
        at: final,
        scale: small ? 0.86 : 1.78,
        phase: 0.16,
        heat: 0.75,
        reach: 1.4,
        halo: 1,
      },
      {
        ...base,
        s: 6.65,
        shape: CRESCENT,
        at: final,
        scale: small ? 0.9 : 1.88,
        phase: 1,
        heat: 0.96,
        reach: 1.4,
        halo: 1.25,
      },
    ];
  }

  private body(moment: Moment): void {
    const { s, time, beat, intro, pointer } = moment;
    const { uniforms } = this;
    const poses = this.poses();
    let index = 0;
    while (index < poses.length - 2 && s >= (poses[index + 1]?.s ?? 99)) index += 1;
    const from = poses[index]!;
    const to = poses[index + 1]!;
    const t = ramp(from.s, to.s, s);
    const morph = from.shape !== to.shape;
    const center = uniforms["uCenter"]!.value as THREE.Vector3;
    center.lerpVectors(from.at, to.at, t);
    const swell = 1 + beat * 0.025;
    const scale = lerp(from.scale, to.scale, t) * swell * lerp(0.4, 1, ramp(0, 0.5, intro));
    uniforms["uScale"]!.value = scale;
    const grown = this.badges ? (uniforms["uLogos"]!.value as number) : 0;
    const key = passKey(from.shape, to.shape);
    this.choose(key === LOGOS && grown > 0.99 ? SHELF : key);
    uniforms["uMix"]!.value = morph ? t : 0;
    const round = !morph && (from.shape === CRESCENT || from.shape === LENS || from.shape === RING);
    uniforms["uBound"]!.value = round ? scale * 1.16 : 7;
    uniforms["uPhase"]!.value = lerp(from.phase, to.phase, t) + (1 - ramp(0, 0.8, intro)) * 0.9;
    uniforms["uHeat"]!.value = lerp(from.heat, to.heat, t) * ramp(0.2, 1, intro);
    uniforms["uThrow"]!.value = lerp(from.reach, to.reach, t);
    uniforms["uHalo"]!.value = lerp(from.halo, to.halo, t) * intro;
    uniforms["uGhost"]!.value = Math.min(1, uniforms["uHalo"]!.value as number) * (1 - this.presence);
    uniforms["uVisible"]!.value = scale > 0.01 ? this.presence * (1 - ramp(0.45, 0.98, grown)) : 0;

    const tilt = new THREE.Euler();
    if (from.shape === FRAME || to.shape === FRAME) {
      const hold = from.shape === FRAME ? (morph ? 1 - t : 1) : t;
      const { x, y, z } = this.world.screenTilt;
      tilt.set(x * hold, y * hold, z * hold);
    } else {
      const sway = from.shape === COLUMN || from.shape === DROPS ? 0 : 1;
      tilt.set(
        (-pointer.y * 0.3 + Math.sin(time * 0.4) * 0.06) * sway,
        (pointer.x * 0.5 + Math.sin(time * 0.31) * 0.1) * sway,
        0,
      );
      if (from.shape === RING || to.shape === RING) tilt.y += Math.sin(time * 0.5) * 0.32;
    }
    const spin = new THREE.Matrix4().makeRotationFromEuler(tilt).transpose();
    (uniforms["uSpin"]!.value as THREE.Matrix3).setFromMatrix4(spin);
    for (const [slot, drop] of this.world.drops.entries())
      this.drops[slot]?.set(drop.x, drop.y, drop.z, drop.r * (1 + 0.4 * grown));
  }

  private choose(key: string): void {
    this.wanted = key;
    const material = this.passes.get(key);
    this.presence = material ? Math.min(1, this.presence + 0.05) : 0;
    const next = material ?? this.passes.get(BARE);
    if (next) this.sheet.material = next;
  }

  label(slot: number): { x: number; y: number } {
    const drop = this.world.drops[slot];
    if (!drop) return { x: 0, y: 0 };
    const at = this.world.focus("galaxy");
    at.add(new THREE.Vector3(drop.x, drop.y - drop.r * 1.2 - 0.1, drop.z)).project(this.camera);
    return { x: (at.x * 0.5 + 0.5) * 100, y: (0.5 - at.y * 0.5) * 100 };
  }

  touch(pointer: THREE.Vector2, s: number): string {
    const { ray, world } = this;
    ray.setFromCamera(pointer, this.camera);
    if (s < 0.5) {
      const letter = world.letterAt(ray);
      if (letter >= 0) return `letter-${letter}`;
    }
    const [from, to] = this.wanted === SHELF ? ["4", "4"] : this.wanted.split("-");
    if (from !== to) return "";
    const center = this.uniforms["uCenter"]!.value as THREE.Vector3;
    const scale = this.uniforms["uScale"]!.value as number;
    const shape = Number(from);
    if (shape === DROPS) {
      const at = new THREE.Vector3();
      const slot = world.drops.findIndex(
        (drop) => ray.ray.distanceToPoint(at.set(drop.x, drop.y, drop.z).add(center)) < drop.r * 1.15,
      );
      return slot < 0 ? "" : `logo-${slot}`;
    }
    const { direction, origin } = ray.ray;
    const near = origin
      .clone()
      .addScaledVector(direction, (center.z - origin.z) / direction.z)
      .sub(center);
    const inside =
      shape === FRAME
        ? Math.abs(near.x) < world.screenBox.x / 2 + 0.2 && Math.abs(near.y) < world.screenBox.y / 2 + 0.2
        : shape === COLUMN
          ? Math.abs(near.x) < 0.6 * scale
          : near.length() < scale;
    return inside ? "glass" : "";
  }

  render(moment: Moment, resting = false): void {
    const { camera, renderer, world } = this;
    const { uniforms } = this;
    const { pointer, s, time, beat } = moment;
    camera.position.set(pointer.x * 0.28, pointer.y * 0.18, EYE);
    camera.lookAt(0, 0, 0);
    camera.updateMatrixWorld();
    const pixel = renderer.domElement.height / (2 * Math.tan(THREE.MathUtils.degToRad(FOV / 2)));
    world.update({ ...moment, pixel });
    uniforms["uLogos"]!.value = span(4.02, 4.3, 4.52, 4.66, s);
    this.body(moment);
    const project = uniforms["uProject"]!.value as THREE.Matrix4;
    project.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
    (uniforms["uUnproject"]!.value as THREE.Matrix4).copy(project).invert();
    uniforms["uTime"]!.value = time;
    uniforms["uBeat"]!.value = beat;
    uniforms["uTrail"]!.value = span(2.7, 2.95, 3.7, 3.95, s);
    uniforms["uDay"]!.value = span(4.72, 4.98, 5.66, 5.92, s);
    uniforms["uShade"]!.value = 1 - span(4.55, 4.75, 5.8, 6.0, s);
    (uniforms["uPointer"]!.value as THREE.Vector2).copy(pointer);
    renderer.setRenderTarget(this.wall);
    renderer.render(world.backdrop, this.flat);
    renderer.setRenderTarget(this.target);
    renderer.render(world.scene, camera);
    this.display(moment);
    this.scout();
    renderer.setRenderTarget(null);
    renderer.render(this.last, this.flat);
    this.adapt(resting);
  }

  private display({ s, time, pointer }: Moment): void {
    const { badges, renderer, shelf } = this;
    if (!badges || s < 3.6 || s > 4.9) return;
    if (shelf.width !== this.target.width) shelf.setSize(this.target.width, this.target.height);
    const grown = this.uniforms["uLogos"]!.value as number;
    badges.update(this.world.drops, this.world.focus("galaxy"), grown, time, pointer);
    renderer.setClearColor(0x000000, 0);
    renderer.setRenderTarget(shelf);
    renderer.render(badges.scene, this.camera);
  }

  private scout(): void {
    const { sheet, renderer } = this;
    const drawn = sheet.material;
    const scout = this.scouts.get(this.wanted);
    if (!scout || drawn !== this.passes.get(this.wanted)) return;
    sheet.material = scout;
    renderer.setRenderTarget(this.head);
    renderer.render(this.last, this.flat);
    sheet.material = drawn;
  }

  settle(moment: Moment): void {
    if (this.soft) {
      this.render(moment);
      return;
    }
    const gl = this.renderer.getContext();
    const pixel = new Uint8Array(4);
    const sync = (): void => gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
    this.render(moment);
    sync();
    const start = performance.now();
    for (let i = 0; i < 3; i += 1) this.render(moment);
    sync();
    const took = (performance.now() - start) / 2;
    if (took < 9) return;
    this.quality = Math.max(0.5, Math.sqrt(9 / took));
    this.quick = -600;
    this.resize();
  }

  private adapt(resting: boolean): void {
    const now = performance.now();
    const took = now - this.lastFrame;
    this.lastFrame = now;
    if (resting || took > 200) return;
    const floor = this.soft ? 0.36 : 0.5;
    this.slow = took > (this.soft ? 42 : 24) ? this.slow + 1 : Math.max(0, this.slow - 0.5);
    this.quick = took < 18 ? this.quick + 1 : 0;
    if (this.slow > 24 && this.quality > floor) {
      this.quality = Math.max(floor, this.quality * 0.82);
      this.slow = 0;
      this.quick = -2400;
      this.resize();
    } else if (this.quick > 600 && this.quality < 1) {
      this.quality = Math.min(1, this.quality * 1.12);
      this.quick = 0;
      this.resize();
    }
  }
}
