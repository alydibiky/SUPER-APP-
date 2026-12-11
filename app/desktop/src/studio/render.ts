// The high-quality render (KR2): the same boxes as the 3D view (scene.ts, tested), dressed in the real-looking
// materials (textures.ts) and lit by a window and the sky, then path-traced (three-gpu-pathtracer, MIT): light
// bounces like in a photo, so the gloss reflects, the wood shows its grain and the corners get soft shadows.
// Everything runs on the laptop's own graphics; nothing is sent anywhere.
import * as THREE from "three";
import { GradientEquirectTexture, WebGLPathTracer } from "three-gpu-pathtracer";
import { boxes, type Box } from "./scene";
import type { Design } from "./layout";
import { LOOKS, swatchCanvas } from "./textures";

const M = 0.001; // mm → m
const TILE = 600; // a texture covers 600 mm of board

function materialFor(id: string, along: "x" | "y", cache: Map<string, THREE.MeshPhysicalMaterial>, fallback: string, rough: number) {
  const key = `${id}|${along}`;
  const hit = cache.get(key);
  if (hit) return hit;
  const look = LOOKS[id];
  const m = new THREE.MeshPhysicalMaterial({ color: look ? 0xffffff : fallback, roughness: look?.rough ?? rough, clearcoat: look?.coat ?? 0, clearcoatRoughness: 0.08 });
  const c = look ? swatchCanvas(id, 512, 512) : null;
  if (c) {
    const t = new THREE.CanvasTexture(c);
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
function boxMesh(b: Box, mat: THREE.Material) {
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

/** The room and the kitchen, ready to render; the camera looks into the corner like the 3D view. */
export function photoScene(d: Design, top = "marble") {
  const scene = new THREE.Scene();
  const cache = new Map<string, THREE.MeshPhysicalMaterial>();
  for (const b of boxes(d, top)) {
    const along = b.part === "front" ? "y" : "x";
    scene.add(boxMesh(b, materialFor(b.mat, along, cache, b.color, b.rough)));
  }
  const A = d.room.a * M, B = Math.max(d.room.b, 2400) * M, H = 2.6;
  // floor: oak planks; walls: warm white paint
  const floor = boxMesh({ unit: "floor", part: "top", x: (A * 1000) / 2, y: -5, z: (B * 1000) / 2, sx: A * 1000 + 600, sy: 10, sz: B * 1000 + 600, color: "#b08a60", rough: 0.55, mat: "floorOak" }, materialFor("floorOak", "x", cache, "#b08a60", 0.55));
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
  const cam = new THREE.PerspectiveCamera(58, 16 / 10, 0.05, 50);
  cam.position.set(A * 1.25, 1.65, B * 1.55);
  cam.lookAt(A * 0.36, 0.95, B * 0.3);
  return { scene, cam };
}

/** Render into `canvas` for `samples` passes (more = cleaner); `onStep` gets 0…1. Returns a PNG data URL. */
export async function renderPhoto(canvas: HTMLCanvasElement, d: Design, top: string, samples = 200, onStep?: (f: number) => void, stop?: () => boolean): Promise<string> {
  const r = new THREE.WebGLRenderer({ canvas, antialias: false, preserveDrawingBuffer: true });
  r.toneMapping = THREE.ACESFilmicToneMapping;
  r.setSize(canvas.width, canvas.height, false);
  const { scene, cam } = photoScene(d, top);
  cam.aspect = canvas.width / canvas.height; cam.updateProjectionMatrix();
  const pt = new WebGLPathTracer(r);
  pt.renderDelay = 0; pt.fadeDuration = 0; pt.minSamples = 1; pt.tiles.set(2, 2); pt.bounces = 6;
  pt.setScene(scene, cam);
  while (pt.samples < samples && !stop?.()) {
    pt.renderSample();
    onStep?.(Math.min(1, pt.samples / samples));
    await new Promise((ok) => setTimeout(ok, 0)); // let the screen breathe between passes
  }
  const url = canvas.toDataURL("image/png");
  pt.dispose(); r.dispose();
  return url;
}
