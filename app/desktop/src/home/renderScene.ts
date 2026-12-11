// Whole home step 4 (HR1): a room rendered at Best quality with the same path tracer, materials and quality settings as
// the kitchen studio (studio/render.ts `renderWith`). The scene is the home's own boxes (home3d.ts); daylight comes in
// through each window of the room; the camera stands where Ali stands in Walk, or at roomCamera's spot.
import * as THREE from "three";
import { GradientEquirectTexture } from "three-gpu-pathtracer";
import { boxMesh, materialFor, renderWith, type Quality } from "../studio/render";
import { material } from "../studio/units";
import { EYE, homeBoxes, WALL_H } from "./geometry3d";
import { len, type Home, type Pt } from "./plan";

const M = 0.001;
const BOUGHT: Record<string, string> = { sofa: "#8a9a8c", armchair: "#9aa68f", fridge: "#e8e8e6", washer: "#f2f2f0", table: "#a07850", chair: "#8a6a48", mattress: "#efe9dd" };

export interface HomeShot { at: Pt; look: Pt; quality: Quality }

export function homePhotoScene(h: Home, shot: HomeShot) {
  const scene = new THREE.Scene();
  const cache = new Map<string, THREE.MeshPhysicalMaterial>();
  const paint = new THREE.MeshPhysicalMaterial({ color: "#efe9df", roughness: 0.9 });
  const glass = new THREE.MeshPhysicalMaterial({ color: "#ffffff", roughness: 0, transmission: 1, thickness: 0.006, ior: 1.5 });
  const door = new THREE.MeshPhysicalMaterial({ color: "#c9a77c", roughness: 0.45 });
  for (const b of homeBoxes(h)) {
    const m = b.part === "wall" ? paint : b.part === "glass" ? glass : b.part === "door" ? door
      : b.part === "bought" ? new THREE.MeshPhysicalMaterial({ color: BOUGHT[b.mat] ?? "#9a9a9a", roughness: 0.85 })
      : b.part === "floor" ? materialFor(b.mat, "x", cache, "#b08a60", 0.55)
      : materialFor(b.mat, b.part === "front" ? "y" : "x", cache, material(b.mat).color, material(b.mat).rough);
    const mesh = boxMesh({ unit: b.id, part: "carcass", x: b.x, y: b.y, z: b.z, sx: b.sx, sy: b.sy, sz: b.sz, color: "", rough: 0, mat: b.mat }, m);
    mesh.rotation.y = b.ry;
    scene.add(mesh);
  }
  // a ceiling over the whole home (white), so the light inside is a room's light
  const xs = h.rooms.flatMap((r) => r.poly.map((p) => p[0])), ys = h.rooms.flatMap((r) => r.poly.map((p) => p[1]));
  const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const ceil = new THREE.Mesh(new THREE.BoxGeometry((x1 - x0 + 400) * M, 0.02, (y1 - y0 + 400) * M), new THREE.MeshPhysicalMaterial({ color: "#f7f5f0", roughness: 0.95 }));
  ceil.position.set(((x0 + x1) / 2) * M, (WALL_H + 10) * M, ((y0 + y1) / 2) * M);
  scene.add(ceil);
  // daylight through every window: a soft light just outside it, facing in
  for (const o of h.openings.filter((o) => o.kind === "window")) {
    const w = h.walls.find((x) => x.id === o.wall); if (!w) continue;
    const L = len(w), ux = (w.b[0] - w.a[0]) / L, uy = (w.b[1] - w.a[1]) / L;
    const c: Pt = [w.a[0] + ux * (o.at + o.w / 2), w.a[1] + uy * (o.at + o.w / 2)];
    for (const s of [1, -1]) {
      const light = new THREE.RectAreaLight("#fff1de", 10, o.w * M, o.h * M);
      const out: Pt = [c[0] + -uy * s * (w.t / 2 + 40), c[1] + ux * s * (w.t / 2 + 40)];
      light.position.set(out[0] * M, (o.sill + o.h / 2) * M, out[1] * M);
      light.lookAt((c[0] - -uy * s * 1000) * M, (o.sill + o.h / 2) * M, (c[1] - ux * s * 1000) * M);
      scene.add(light);
    }
  }
  // a little fill light by the camera, and the sky outside
  const fill = new THREE.PointLight("#fff6ea", 6, 0, 2); fill.position.set(shot.at[0] * M, (WALL_H - 200) * M, shot.at[1] * M); scene.add(fill);
  const sky = new GradientEquirectTexture(); sky.topColor.set("#dfe9f5"); sky.bottomColor.set("#8f8a80"); sky.update();
  scene.environment = sky; scene.background = new THREE.Color("#dfe6ee"); scene.environmentIntensity = 0.8;
  const cam = new THREE.PerspectiveCamera(62, 16 / 10, 0.05, 80);
  cam.position.set(shot.at[0] * M, EYE * M, shot.at[1] * M);
  cam.lookAt(shot.look[0] * M, (EYE - 350) * M, shot.look[1] * M);
  return { scene, cam };
}

/** Render the shot into `canvas`; returns the PNG (full size). */
export function renderHome(canvas: HTMLCanvasElement, h: Home, shot: HomeShot, onStep?: (f: number) => void, stop?: () => boolean): Promise<string> {
  const mats = [...new Set(homeBoxes(h).filter((b) => b.part === "floor" || b.part === "body" || b.part === "front").map((b) => b.mat))];
  return renderWith(canvas, () => homePhotoScene(h, shot), mats, shot.quality, onStep, stop);
}
