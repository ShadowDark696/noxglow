import * as THREE from "three";
import { FINAL_FRAGMENT, SCREEN_VERTEX } from "./shaders";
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
  private readonly flat = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
  private readonly last = new THREE.Scene();
  private readonly pass: THREE.ShaderMaterial;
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
    this.renderer.toneMapping = THREE.NoToneMapping;
    this.renderer.outputColorSpace = THREE.LinearSRGBColorSpace;
    this.world = new World(video, light);
    this.target = new THREE.WebGLRenderTarget(4, 4, {
      type: THREE.HalfFloatType,
      generateMipmaps: true,
      minFilter: THREE.LinearMipmapLinearFilter,
      magFilter: THREE.LinearFilter,
      samples: light ? 2 : 4,
      depthTexture: new THREE.DepthTexture(4, 4, THREE.UnsignedIntType),
    });
    const marks = new THREE.TextureLoader().load("./logos.webp");
    marks.colorSpace = THREE.SRGBColorSpace;
    marks.premultiplyAlpha = true;
    this.pass = new THREE.ShaderMaterial({
      vertexShader: SCREEN_VERTEX,
      fragmentShader: FINAL_FRAGMENT,
      depthTest: false,
      depthWrite: false,
      uniforms: {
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
        uFrom: { value: 0 },
        uTo: { value: 0 },
        uMix: { value: 0 },
        uPhase: { value: 0 },
        uHeat: { value: 0 },
        uThrow: { value: 1 },
        uHalo: { value: 0 },
        uDay: { value: 0 },
        uShade: { value: 0 },
        uTrail: { value: 0 },
        uMarks: { value: marks },
        uLogos: { value: 0 },
        uVisible: { value: 1 },
        uBox: { value: this.world.screenBox },
        uDrops: { value: this.drops },
        uPointer: { value: new THREE.Vector2() },
        uLods: { value: 3 },
      },
    });
    const sheet = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), this.pass);
    sheet.frustumCulled = false;
    this.last.add(sheet);
    this.resize();
  }

  resize(): void {
    const canvas = this.renderer.domElement;
    const w = canvas.clientWidth || innerWidth;
    const h = canvas.clientHeight || innerHeight;
    const ratio = Math.min(devicePixelRatio, this.light ? 1.6 : 1.5) * this.quality;
    this.renderer.setPixelRatio(ratio);
    this.renderer.setSize(w, h, false);
    const size = this.renderer.getDrawingBufferSize(new THREE.Vector2());
    this.target.setSize(size.x, size.y);
    this.camera.aspect = w / h;
    this.camera.updateProjectionMatrix();
    const tall = 2 * EYE * Math.tan(THREE.MathUtils.degToRad(FOV / 2));
    this.view = { w: tall * this.camera.aspect, h: tall, narrow: w / h < 0.9 };
    this.world.resize(this.view);
    this.uniform("uSize").copy(size);
    this.pass.uniforms["uLods"]!.value = Math.log2(size.y / 100);
  }

  private uniform(name: string): THREE.Vector2 {
    return this.pass.uniforms[name]?.value as THREE.Vector2;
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
    const { uniforms } = this.pass;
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
    uniforms["uFrom"]!.value = from.shape;
    uniforms["uTo"]!.value = to.shape;
    uniforms["uMix"]!.value = morph ? t : 0;
    const round = !morph && (from.shape === CRESCENT || from.shape === LENS || from.shape === RING);
    uniforms["uBound"]!.value = round ? scale * 1.16 : 7;
    uniforms["uPhase"]!.value = lerp(from.phase, to.phase, t) + (1 - ramp(0, 0.8, intro)) * 0.9;
    uniforms["uHeat"]!.value = lerp(from.heat, to.heat, t) * ramp(0.2, 1, intro);
    uniforms["uThrow"]!.value = lerp(from.reach, to.reach, t);
    uniforms["uHalo"]!.value = lerp(from.halo, to.halo, t) * intro;
    uniforms["uVisible"]!.value = scale > 0.01 ? 1 : 0;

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
      this.drops[slot]?.set(drop.x, drop.y, drop.z, drop.r);
  }

  label(slot: number): { x: number; y: number } {
    const drop = this.world.drops[slot];
    if (!drop) return { x: 0, y: 0 };
    const at = this.world.focus("galaxy");
    at.add(new THREE.Vector3(drop.x, drop.y - drop.r - 0.1, drop.z)).project(this.camera);
    return { x: (at.x * 0.5 + 0.5) * 100, y: (0.5 - at.y * 0.5) * 100 };
  }

  render(moment: Moment): void {
    const { camera, renderer, world } = this;
    const { uniforms } = this.pass;
    const { pointer, s, time, beat } = moment;
    camera.position.set(pointer.x * 0.28, pointer.y * 0.18, EYE);
    camera.lookAt(0, 0, 0);
    camera.updateMatrixWorld();
    const pixel = renderer.domElement.height / (2 * Math.tan(THREE.MathUtils.degToRad(FOV / 2)));
    world.update({ ...moment, pixel });
    this.body(moment);
    const project = uniforms["uProject"]!.value as THREE.Matrix4;
    project.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
    (uniforms["uUnproject"]!.value as THREE.Matrix4).copy(project).invert();
    uniforms["uTime"]!.value = time;
    uniforms["uBeat"]!.value = beat;
    uniforms["uTrail"]!.value = span(2.7, 2.95, 3.7, 3.95, s);
    uniforms["uLogos"]!.value = span(4.0, 4.2, 4.62, 4.76, s);
    uniforms["uDay"]!.value = span(4.72, 4.98, 5.66, 5.92, s);
    uniforms["uShade"]!.value = 1 - span(4.55, 4.75, 5.8, 6.0, s);
    (uniforms["uPointer"]!.value as THREE.Vector2).copy(pointer);
    renderer.setRenderTarget(this.target);
    renderer.render(world.scene, camera);
    renderer.setRenderTarget(null);
    renderer.render(this.last, this.flat);
    this.adapt();
  }

  private adapt(): void {
    const now = performance.now();
    const took = now - this.lastFrame;
    this.lastFrame = now;
    if (took > 200) return;
    this.slow = took > 24 ? this.slow + 1 : Math.max(0, this.slow - 0.5);
    this.quick = took < 18 ? this.quick + 1 : 0;
    if (this.slow > 24 && this.quality > 0.5) {
      this.quality = Math.max(0.5, this.quality * 0.82);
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
