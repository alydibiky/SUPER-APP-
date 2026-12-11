// The high-quality render (KR2): the same boxes as the 3D view (scene.ts, tested), dressed in the real-looking
// materials (textures.ts) and lit by a window and the sky, then path-traced (three-gpu-pathtracer, MIT): light
// bounces like in a photo, so the gloss reflects, the wood shows its grain and the corners get soft shadows.
// Everything runs on the laptop's own graphics; nothing is sent anywhere.
import * as THREE from "three";
import { GradientEquirectTexture, WebGLPathTracer } from "three-gpu-pathtracer";
import { boxes, type Box } from "./scene";
import type { Design } from "./layout";
import { lookOf, swatchCanvas, swatchReady } from "./textures";
import { PLINTH } from "./scene";

const M = 0.001; // mm → m
const TILE = 600; // a texture covers 600 mm of board

/** The real-looking material for a material id (textures for wood, marble and Ali's photos), cached per direction. */
export function materialFor(id: string, along: "x" | "y", cache: Map<string, THREE.MeshPhysicalMaterial>, fallback: string, rough: number) {
  const key = `${id}|${along}`;
  const hit = cache.get(key);
  if (hit) return hit;
  const look = id ? lookOf(id) : null;
  const m = new THREE.MeshPhysicalMaterial({ color: look ? 0xffffff : fallback, roughness: look?.rough ?? rough, clearcoat: look?.coat ?? 0, clearcoatRoughness: 0.08 });
  let t: THREE.CanvasTexture | null = null;
  const c = look ? swatchCanvas(id, 512, 512, () => { if (t) t.needsUpdate = true; }) : null; // a photo arrives later
  if (c) {
    t = new THREE.CanvasTexture(c);
    t.colorSpace = THREE.SRGBColorSpace;
    t.wrapS = t.wrapT = THREE.RepeatWrapping;
    if (along === "y") { t.center.set(0.5, 0.5); t.rotation = Math.PI / 2; } // doors: the grain runs up
    m.map = t;
  }
  if (!id) { m.color.set("#1b1b1b"); m.metalness = 0.9; m.roughness = 0.25; } // the black handles: metal
  cache.set(key, m);
  return m;
}

/** A box whose texture keeps its real size (UVs in units of TILE mm, not stretched per face). */
export function boxMesh(b: Box, mat: THREE.Material) {
  const g = new THREE.BoxGeometry(b.sx * M, b.sy * M, b.sz * M);
  const uv = g.getAttribute("uv") as THREE.BufferAttribute;
  // faces: +x, −x (z by y), +y, −y (x by z), +z, −z (x by y): 4 vertices each
  const size: [number, number][] = [[b.sz, b.sy], [b.sz, b.sy], [b.sx, b.sz], [b.sx, b.sz], [b.sx, b.sy], [b.sx, b.sy]];
  for (let f = 0; f < 6; f++) for (let v = 0; v < 4; v++) {
    const i = f * 4 + v;
    uv.setXY(i, (uv.getX(i) * size[f][0]) / TILE, (uv.getY(i) * size[f][1]) / TILE);
  }
  const mesh = new THREE.Mesh(g, mat);
  mesh.position.set(b.x * M, b.y * M, b.z * M);
  return mesh;
}

export type Angle = "corner" | "wall" | "island";
export const ANGLES: Angle[] = ["corner", "wall", "island"];
/** Where the camera stands (m) and what it looks at, for each angle (RR3): into the corner; facing wall A from across
 *  the room; from beside the island towards the corner. Eye height 1.6–1.7 m, like a person standing. */
export function cameraFor(angle: Angle, d: Design): { at: [number, number, number]; look: [number, number, number]; fov: number } {
  const A = d.room.a * M, B = Math.max(d.room.b, 2400) * M;
  if (angle === "wall") return { at: [A / 2, 1.6, B * 1.45 + 0.8], look: [A / 2, 1.05, 0], fov: 55 };
  if (angle === "island") return { at: [A * 0.92, 1.65, B * 1.0], look: [A * 0.2, 0.9, B * 0.15], fov: 52 };
  return { at: [A * 1.25, 1.65, B * 1.55], look: [A * 0.36, 0.95, B * 0.3], fov: 58 };
}

/** The quality settings (RR1): Quick for a first look; Best as clean as the path tracer gets (many passes, more light
 *  bounces, twice the size, then shown at the screen's size); the laptop's graphics do the work. */
export const QUALITY = {
  quick: { samples: 64, bounces: 5, scale: 1 },
  best: { samples: 2000, bounces: 10, scale: 2 },
} as const;
export type Quality = keyof typeof QUALITY;

/** The room and the kitchen, ready to render. */
export function photoScene(d: Design, top = "marble", angle: Angle = "corner", floorId = "floorOak") {
  const scene = new THREE.Scene();
  const cache = new Map<string, THREE.MeshPhysicalMaterial>();
  const plinthMat = new THREE.MeshPhysicalMaterial({ color: "#2a2826", roughness: 0.7 });
  for (const b of boxes(d, top)) {
    const along = b.part === "front" ? "y" : "x";
    scene.add(boxMesh(b, materialFor(b.mat, along, cache, b.color, b.rough)));
    // a floor unit stands on a plinth (kick board) set 50 mm back all round, like a fitted kitchen
    if (b.part === "carcass" && Math.abs(b.y - b.sy / 2 - PLINTH) < 1)
      scene.add(boxMesh({ ...b, y: PLINTH / 2, sy: PLINTH, sx: Math.max(10, b.sx - 100), sz: Math.max(10, b.sz - 100), mat: "", color: "#2a2826", rough: 0.7 }, plinthMat));
  }
  const A = d.room.a * M, B = Math.max(d.room.b, 2400) * M, H = 2.6;
  // floor: oak planks; walls: warm white paint
  const floor = boxMesh({ unit: "floor", part: "top", x: (A * 1000) / 2, y: -5, z: (B * 1000) / 2, sx: A * 1000 + 600, sy: 10, sz: B * 1000 + 600, color: "#b08a60", rough: 0.55, mat: floorId }, materialFor(floorId, "x", cache, "#b08a60", 0.55));
  scene.add(floor);
  const paint = new THREE.MeshPhysicalMaterial({ color: "#efe9df", roughness: 0.9 });
  const wallA = new THREE.Mesh(new THREE.BoxGeometry(A + 0.3, H, 0.05), paint); wallA.position.set(A / 2, H / 2, -0.025); scene.add(wallA);
  const wallB = new THREE.Mesh(new THREE.BoxGeometry(0.05, H, B + 0.3), paint); wallB.position.set(-0.025, H / 2, B / 2); scene.add(wallB);
  // daylight: a window-sized soft light high on the open side, a little sun, and the sky all round
  const win = new THREE.RectAreaLight("#fff1de", 14, 2.4, 1.6);
  win.position.set(A * 0.85, 2.0, B + 0.9); win.lookAt(A * 0.4, 0.8, B * 0.3); scene.add(win);
  const sun = new THREE.DirectionalLight("#ffe9cf", 1.2); sun.position.set(A + 2, 4, B + 3); scene.add(sun);
  const sky = new GradientEquirectTexture();
  sky.topColor.set("#dfe9f5"); sky.bottomColor.set("#8f8a80"); sky.update();
  scene.environment = sky; scene.background = new THREE.Color("#e9e4dc");
  scene.environmentIntensity = 0.9;
  const c = cameraFor(angle, d);
  const cam = new THREE.PerspectiveCamera(c.fov, 16 / 10, 0.05, 50);
  cam.position.set(...c.at);
  cam.lookAt(...c.look);
  return { scene, cam };
}

/** Every material id the design uses (to wait for photos of Ali's own samples before rendering). */
export const usedMaterials = (d: Design, top: string) => [...new Set(boxes(d, top).map((b) => b.mat).filter(Boolean))];

export interface RenderJob { design: Design; top: string; angle: Angle; quality: Quality; floor?: string }
/** Render into `canvas` (its size × the quality's scale); `onStep` gets 0…1; `stop` ends early with what is there.
 *  Returns a PNG data URL. */
export async function renderPhoto(canvas: HTMLCanvasElement, job: RenderJob, onStep?: (f: number) => void, stop?: () => boolean): Promise<string> {
  return renderWith(canvas, () => photoScene(job.design, job.top, job.angle, job.floor), usedMaterials(job.design, job.top), job.quality, onStep, stop);
}

/** The one path-tracing loop (kitchen and whole home): waits for the samples' photos, renders `quality`'s passes at its
 *  scale, shows progress, stops early on `stop`, returns the full-size PNG. */
export async function renderWith(canvas: HTMLCanvasElement, build: () => { scene: THREE.Scene; cam: THREE.PerspectiveCamera }, materials: string[], quality: Quality, onStep?: (f: number) => void, stop?: () => boolean): Promise<string> {
  const q = QUALITY[quality];
  await Promise.all(materials.map((id) => swatchReady(id, 512, 512)));
  const w = canvas.width * q.scale, h = canvas.height * q.scale;
  const work = q.scale === 1 ? canvas : document.createElement("canvas");
  work.width = w; work.height = h;
  const r = new THREE.WebGLRenderer({ canvas: work, antialias: false, preserveDrawingBuffer: true });
  r.toneMapping = THREE.ACESFilmicToneMapping;
  r.setSize(w, h, false);
  const { scene, cam } = build();
  cam.aspect = w / h; cam.updateProjectionMatrix();
  const pt = new WebGLPathTracer(r);
  pt.renderDelay = 0; pt.fadeDuration = 0; pt.minSamples = 1; pt.tiles.set(2, 2); pt.bounces = q.bounces;
  pt.multipleImportanceSampling = true; pt.filterGlossyFactor = 0.25;
  pt.setScene(scene, cam);
  const show = () => { if (work !== canvas) canvas.getContext("2d")?.drawImage(work, 0, 0, canvas.width, canvas.height); };
  try {
    let shown = 0;
    while (pt.samples < q.samples && !stop?.()) {
      pt.renderSample();
      onStep?.(Math.min(1, pt.samples / q.samples));
      if (pt.samples - shown >= 8) { show(); shown = pt.samples; }
      await new Promise((ok) => setTimeout(ok, 0)); // let the screen breathe between passes
    }
    show();
    return work.toDataURL("image/png"); // the full-size picture is what is saved
  } finally { pt.dispose(); r.dispose(); }
}
