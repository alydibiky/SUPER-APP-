// Whole home step 3 (HE2, HR2, HR3): the home in 3D with three.js (0.187.0, MIT). It only draws what home3d.ts
// worked out. Three ways to look: "3D" (drag to turn, wheel to zoom), "Dollhouse" (from above with no roof; click a
// room to fly into it) and "Walk" (eye height 1.6 m; W A S D or the arrows to walk, drag to look; walls and furniture
// stop you). Click a door, a wardrobe door or a drawer to open or close it; a door that would hit furniture says so.
import { useEffect, useRef, useState } from "react";
import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { t, type Lang } from "../i18n";
import { boxMesh, materialFor } from "../studio/render";
import { material } from "../studio/units";
import { canStand, doorBlockedBy, EYE, homeBoxes, walkFacing, walkStart, type B3 } from "./geometry3d";
import type { Home, Pt } from "./plan";

export type View = "3d" | "dollhouse" | "walk";
const M = 0.001;
const BOUGHT_COLOR: Record<string, string> = { sofa: "#8a9a8c", armchair: "#9aa68f", fridge: "#e8e8e6", washer: "#f2f2f0", table: "#a07850", chair: "#8a6a48", mattress: "#efe9dd" };

export function Home3D({ h, view, lang, onMsg, onShot }: { h: Home; view: View; lang: Lang; onMsg: (m: string) => void; onShot?: (at: Pt, look: Pt) => void }) {
  const host = useRef<HTMLDivElement>(null);
  const mats = useRef(new Map<string, THREE.MeshPhysicalMaterial>());
  const world = useRef<{ r: THREE.WebGLRenderer; scene: THREE.Scene; cam: THREE.PerspectiveCamera; ctl: OrbitControls; group: THREE.Group } | null>(null);
  const [open, setOpen] = useState<Record<string, number>>({});
  const target = useRef<Record<string, number>>({});
  const walker = useRef<{ p: Pt; yaw: number; pitch: number; keys: Set<string> }>({ p: [0, 0], yaw: 0, pitch: 0, keys: new Set() });
  const [noGl, setNoGl] = useState(false);
  const hRef = useRef(h); hRef.current = h;
  const viewRef = useRef(view); viewRef.current = view;

  // the world (once)
  useEffect(() => {
    const el = host.current;
    if (!el) return;
    let r: THREE.WebGLRenderer;
    try { r = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true }); } catch { setNoGl(true); return; }
    r.setPixelRatio(Math.min(2, window.devicePixelRatio || 1));
    el.appendChild(r.domElement);
    const scene = new THREE.Scene();
    const bg = () => { const p = document.createElement("i"); p.style.color = "var(--soft3d)"; el.appendChild(p); const c = getComputedStyle(p).color; p.remove(); try { return new THREE.Color().setStyle(c || "#e9eeec"); } catch { return new THREE.Color("#e9eeec"); } };
    scene.background = bg();
    const watch = new MutationObserver(() => { scene.background = bg(); });
    watch.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme", "class", "style"] });
    const cam = new THREE.PerspectiveCamera(55, 1, 0.05, 200);
    const ctl = new OrbitControls(cam, r.domElement);
    ctl.enableDamping = true;
    scene.add(new THREE.HemisphereLight(0xffffff, 0x8a8170, 1.15));
    const sun = new THREE.DirectionalLight(0xffffff, 1.5); sun.position.set(6, 12, 4); scene.add(sun);
    const group = new THREE.Group(); scene.add(group);
    world.current = { r, scene, cam, ctl, group };
    const size = () => { const w = el.clientWidth || 300, hh = el.clientHeight || 240; r.setSize(w, hh); cam.aspect = w / hh; cam.updateProjectionMatrix(); };
    size();
    const ro = new ResizeObserver(size); ro.observe(el);
    let raf = 0, last = performance.now();
    const tick = (now: number) => {
      const dt = Math.min(0.05, (now - last) / 1000); last = now;
      // doors ease towards where they were asked to be
      let moved = false;
      setOpen((o) => {
        const n = { ...o };
        for (const [k, v] of Object.entries(target.current)) { const c = n[k] ?? 0; if (Math.abs(c - v) > 0.001) { n[k] = c + Math.sign(v - c) * Math.min(Math.abs(v - c), dt * 2.5); moved = true; } }
        return moved ? n : o;
      });
      if (viewRef.current === "walk") {
        const wk = walker.current, sp = 1400 * dt; // 1.4 m/s
        const f = (wk.keys.has("w") || wk.keys.has("arrowup") ? 1 : 0) - (wk.keys.has("s") || wk.keys.has("arrowdown") ? 1 : 0);
        const sd = (wk.keys.has("d") || wk.keys.has("arrowright") ? 1 : 0) - (wk.keys.has("a") || wk.keys.has("arrowleft") ? 1 : 0);
        if (f || sd) {
          const dx = (Math.sin(wk.yaw) * f + Math.cos(wk.yaw) * sd) * sp, dz = (-Math.cos(wk.yaw) * f + Math.sin(wk.yaw) * sd) * sp;
          // walls and furniture stop you; slide along them (try each direction on its own)
          for (const step of [[dx, dz], [dx, 0], [0, dz]] as const) { const p: Pt = [wk.p[0] + step[0], wk.p[1] + step[1]]; if (canStand(hRef.current, p)) { wk.p = p; break; } }
        }
        cam.position.set(wk.p[0] * M, EYE * M, wk.p[1] * M);
        cam.lookAt(new THREE.Vector3((wk.p[0] + Math.sin(wk.yaw) * 1000) * M, (EYE + Math.tan(wk.pitch) * 1000) * M, (wk.p[1] - Math.cos(wk.yaw) * 1000) * M));
      } else ctl.update();
      r.render(scene, cam);
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    // click (not a drag): a door / front opens or closes; in the dollhouse a floor flies you into its room
    const ray = new THREE.Raycaster();
    let down = { x: 0, y: 0 }, dragging = false;
    const onDown = (e: PointerEvent) => { down = { x: e.clientX, y: e.clientY }; dragging = true; };
    const onMove = (e: PointerEvent) => {
      if (!dragging || viewRef.current !== "walk") return;
      const wk = walker.current;
      wk.yaw += e.movementX * 0.004; wk.pitch = Math.max(-0.9, Math.min(0.9, wk.pitch - e.movementY * 0.004));
    };
    const onUp = (e: PointerEvent) => {
      dragging = false;
      if (Math.hypot(e.clientX - down.x, e.clientY - down.y) > 4) return;
      const b = r.domElement.getBoundingClientRect();
      ray.setFromCamera(new THREE.Vector2(((e.clientX - b.left) / b.width) * 2 - 1, -((e.clientY - b.top) / b.height) * 2 + 1), cam);
      const hit = ray.intersectObjects(group.children, false)[0];
      const bx = hit?.object.userData.box as B3 | undefined;
      if (!bx) return;
      if (bx.part === "door" || bx.part === "front") {
        const id = bx.id;
        if (bx.part === "door") {
          const o = hRef.current.openings.find((x) => x.id === id);
          const by = o && doorBlockedBy(hRef.current, o);
          if (by) { const f = hRef.current.furniture?.find((x) => x.id === by); onMsg(t(lang, "hm.doorBlocked", { what: f?.name ?? by })); return; }
        }
        target.current = { ...target.current, [id]: (target.current[id] ?? 0) > 0.5 ? 0 : 1 };
        onMsg("");
      } else if (bx.part === "floor" && viewRef.current === "dollhouse") {
        const room = hRef.current.rooms.find((x) => x.id === bx.of);
        if (room) { const xs = room.poly.map((p) => p[0]), ys = room.poly.map((p) => p[1]); fly(cam, ctl, [(Math.min(...xs) + Math.max(...xs)) / 2, (Math.min(...ys) + Math.max(...ys)) / 2], Math.max(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys))); onMsg(room.name); }
      }
    };
    const key = (on: boolean) => (e: KeyboardEvent) => { if (viewRef.current !== "walk") return; const k = e.key.toLowerCase(); if (["w", "a", "s", "d", "arrowup", "arrowdown", "arrowleft", "arrowright"].includes(k)) { e.preventDefault(); if (on) walker.current.keys.add(k); else walker.current.keys.delete(k); } };
    const kd = key(true), ku = key(false);
    r.domElement.tabIndex = 0;
    r.domElement.addEventListener("pointerdown", onDown);
    window.addEventListener("pointermove", onMove);
    r.domElement.addEventListener("pointerup", onUp);
    r.domElement.addEventListener("keydown", kd);
    r.domElement.addEventListener("keyup", ku);
    return () => { for (const m of mats.current.values()) { m.map?.dispose(); m.dispose(); } mats.current.clear(); cancelAnimationFrame(raf); ro.disconnect(); watch.disconnect(); ctl.dispose(); window.removeEventListener("pointermove", onMove); r.dispose(); el.removeChild(r.domElement); world.current = null; };
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  // the camera for each view
  useEffect(() => {
    const w = world.current;
    if (!w) return;
    const xs = h.rooms.flatMap((r) => r.poly.map((p) => p[0])), ys = h.rooms.flatMap((r) => r.poly.map((p) => p[1]));
    const cx = (Math.min(...xs) + Math.max(...xs)) / 2, cz = (Math.min(...ys) + Math.max(...ys)) / 2, span = Math.max(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys));
    w.ctl.enabled = view !== "walk";
    if (view === "walk") {
      const s = walkStart(h);
      const p0: Pt = s ?? [cx, cz];
      walker.current = { ...walker.current, p: p0, yaw: walkFacing(h, p0), pitch: -0.05 };
      w.r.domElement.focus();
    } else if (view === "dollhouse") {
      w.ctl.target.set(cx * M, 0, cz * M);
      w.cam.position.set(cx * M, span * 1.05 * M, (cz + span * 0.55) * M);
    } else {
      w.ctl.target.set(cx * M, 1.0, cz * M);
      w.cam.position.set((cx + span * 0.75) * M, span * 0.6 * M, (cz + span * 0.9) * M);
    }
    w.ctl.update();
  }, [view]); // eslint-disable-line react-hooks/exhaustive-deps

  // the boxes (again whenever the home or a door changes)
  useEffect(() => {
    const w = world.current;
    if (!w) return;
    for (const c of [...w.group.children]) { w.group.remove(c); (c as THREE.Mesh).geometry?.dispose(); }
    const wallMat = new THREE.MeshStandardMaterial({ color: 0xf3f0ea, roughness: 0.95 });
    const glass = new THREE.MeshPhysicalMaterial({ color: 0xbfd9e6, roughness: 0.05, transmission: 0.6, transparent: true, opacity: 0.35 });
    const doorMat = new THREE.MeshStandardMaterial({ color: 0xc9a77c, roughness: 0.5 });
    for (const b of homeBoxes(h, open)) {
      const m = b.part === "wall" ? wallMat : b.part === "glass" ? glass : b.part === "door" ? doorMat
        : b.part === "bought" ? new THREE.MeshStandardMaterial({ color: BOUGHT_COLOR[b.mat] ?? "#9a9a9a", roughness: 0.8 })
        : b.part === "floor" ? materialFor(b.mat, "x", mats.current, "#c9a77c", 0.6)
        : materialFor(b.mat, b.part === "front" ? "y" : "x", mats.current, material(b.mat).color, material(b.mat).rough);
      const mesh = boxMesh({ unit: b.id, part: "carcass", x: b.x, y: b.y, z: b.z, sx: b.sx, sy: b.sy, sz: b.sz, color: "", rough: 0, mat: b.mat }, m);
      mesh.rotation.y = b.ry;
      mesh.userData.box = b;
      w.group.add(mesh);
    }
  }, [h, open]);

  return (
    <div className="st-3d hm-3d" ref={host} role="img" aria-label={t(lang, `hm.v.${view}` as const)} data-testid="hm-3d">
      {noGl && <p className="mute small st-nogl">{t(lang, "hm.noGl")}</p>}
      {view === "walk" && <p className="hm-walkhelp small">{t(lang, "hm.walkHelp")}</p>}
      {view === "walk" && onShot && <button className="gold hm-shotbtn" onClick={() => { const w = walker.current; onShot([Math.round(w.p[0]), Math.round(w.p[1])], [Math.round(w.p[0] + Math.sin(w.yaw) * 3000), Math.round(w.p[1] - Math.cos(w.yaw) * 3000)]); }} data-testid="hm-shot">📷 {t(lang, "hm.renderView")}</button>}
    </div>
  );
}

/** The dollhouse's fly-in: look down into one room from above its middle. */
function fly(cam: THREE.PerspectiveCamera, ctl: OrbitControls, c: Pt, span: number) {
  ctl.target.set(c[0] * M, 0.6, c[1] * M);
  cam.position.set(c[0] * M, Math.max(3000, span * 1.3) * M, (c[1] + span * 0.6) * M);
  ctl.update();
}
