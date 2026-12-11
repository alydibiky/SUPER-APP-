// Design studio KV2: the live 3D view (three.js 0.187.0, MIT). Drag to turn, wheel to zoom, click a unit to pick it.
// It only draws the boxes `scene.ts` worked out; every size comes from the design.
import { useEffect, useRef, useState } from "react";
import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { boxes } from "./scene";
import { boxMesh, materialFor } from "./render";
import type { Design } from "./layout";

export function View3D({ design, top, selected, onPick, label, real = true }: { design: Design; top: string; selected: string | null; onPick: (id: string | null) => void; label: string; real?: boolean }) {
  const mats = useRef(new Map<string, THREE.MeshPhysicalMaterial>()); // RM4: the real look's materials, made once
  const host = useRef<HTMLDivElement>(null);
  const world = useRef<{ r: THREE.WebGLRenderer; scene: THREE.Scene; cam: THREE.PerspectiveCamera; ctl: OrbitControls; group: THREE.Group } | null>(null);
  const [noGl, setNoGl] = useState(false);

  useEffect(() => {
    const el = host.current;
    if (!el) return;
    let r: THREE.WebGLRenderer;
    try { r = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true }); } catch { setNoGl(true); return; }
    r.setPixelRatio(Math.min(2, window.devicePixelRatio || 1));
    el.appendChild(r.domElement);
    const scene = new THREE.Scene();
    // the browser resolves light-dark(…) only on a real colour property, so read it back from a probe element
    const bg = () => {
      const probe = document.createElement("i");
      probe.style.color = "var(--soft3d)"; el.appendChild(probe);
      const c = getComputedStyle(probe).color; probe.remove();
      try { return new THREE.Color().setStyle(c || "#e9eeec"); } catch { return new THREE.Color("#e9eeec"); }
    };
    scene.background = bg();
    const watch = new MutationObserver(() => { scene.background = bg(); });
    watch.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme", "class", "style"] });
    const cam = new THREE.PerspectiveCamera(45, 1, 0.05, 100);
    cam.position.set(4.2, 3.0, 4.6);
    const ctl = new OrbitControls(cam, r.domElement);
    ctl.target.set(1.4, 0.8, 1.0);
    ctl.enableDamping = true;
    scene.add(new THREE.HemisphereLight(0xffffff, 0x8a8170, 1.1));
    const sun = new THREE.DirectionalLight(0xffffff, 1.6);
    sun.position.set(3, 5, 4);
    scene.add(sun);
    const group = new THREE.Group();
    scene.add(group);
    world.current = { r, scene, cam, ctl, group };
    const size = () => { const w = el.clientWidth || 300, h = el.clientHeight || 240; r.setSize(w, h); cam.aspect = w / h; cam.updateProjectionMatrix(); };
    size();
    const ro = new ResizeObserver(size); ro.observe(el);
    let raf = 0;
    const tick = () => { ctl.update(); r.render(scene, cam); raf = requestAnimationFrame(tick); };
    tick();
    // click (not drag) picks a unit
    const ray = new THREE.Raycaster();
    let down = { x: 0, y: 0 };
    const onDown = (e: PointerEvent) => { down = { x: e.clientX, y: e.clientY }; };
    const onUp = (e: PointerEvent) => {
      if (Math.hypot(e.clientX - down.x, e.clientY - down.y) > 4) return;
      const b = r.domElement.getBoundingClientRect();
      ray.setFromCamera(new THREE.Vector2(((e.clientX - b.left) / b.width) * 2 - 1, -((e.clientY - b.top) / b.height) * 2 + 1), cam);
      const hit = ray.intersectObjects(group.children, false)[0];
      const id = (hit?.object.userData.unit as string | undefined) ?? null;
      onPick(id && id !== "top" ? id : null);
    };
    r.domElement.addEventListener("pointerdown", onDown);
    r.domElement.addEventListener("pointerup", onUp);
    return () => { for (const m of mats.current.values()) { m.map?.dispose(); m.dispose(); } mats.current.clear(); cancelAnimationFrame(raf); ro.disconnect(); watch.disconnect(); ctl.dispose(); r.dispose(); el.removeChild(r.domElement); world.current = null; };
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  // the design → boxes (again whenever it changes)
  useEffect(() => {
    const w = world.current;
    if (!w) return;
    for (const c of [...w.group.children]) { w.group.remove(c); (c as THREE.Mesh).geometry?.dispose(); }
    const floor = new THREE.Mesh(new THREE.PlaneGeometry(design.room.a / 1000 + 1, Math.max(design.room.b, 2400) / 1000 + 1.5), new THREE.MeshStandardMaterial({ color: 0xd8d2c4, roughness: 0.9 }));
    floor.rotation.x = -Math.PI / 2; floor.position.set(design.room.a / 2000, 0, Math.max(design.room.b, 2400) / 2000);
    w.group.add(floor);
    const wallMat = new THREE.MeshStandardMaterial({ color: 0xf1efe9, roughness: 0.95, side: THREE.DoubleSide });
    const wa = new THREE.Mesh(new THREE.PlaneGeometry(design.room.a / 1000, 2.6), wallMat); wa.position.set(design.room.a / 2000, 1.3, 0); w.group.add(wa);
    if (design.room.shape === "L") { const wb = new THREE.Mesh(new THREE.PlaneGeometry(design.room.b / 1000, 2.6), wallMat); wb.rotation.y = Math.PI / 2; wb.position.set(0, 1.3, design.room.b / 2000); w.group.add(wb); }
    const gold = new THREE.MeshStandardMaterial({ color: 0xe9b949, roughness: 0.5 });
    for (const b of boxes(design, top)) {
      const pick = selected && b.unit === selected && b.part !== "handle";
      const m = pick ? boxMesh(b, gold)
        : real ? boxMesh(b, materialFor(b.mat, b.part === "front" ? "y" : "x", mats.current, b.color, b.rough))
        : boxMesh(b, new THREE.MeshStandardMaterial({ color: b.color, roughness: b.rough, metalness: b.part === "handle" ? 0.6 : 0 }));
      m.userData.unit = b.unit;
      w.group.add(m);
    }
  }, [design, top, selected, real]);

  return (
    <div className="st-3d" ref={host} role="img" aria-label={label} data-testid="st-3d">
      {noGl && <p className="mute small st-nogl">{label}</p>}
    </div>
  );
}
