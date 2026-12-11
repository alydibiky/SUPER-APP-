// Whole home step 5 (Ali's OK 2026-12-11, HD1 in mockups/home_combined.html): drawings by code.
// One drawing (lines, arcs and texts in millimetres) → two files:
// - DXF (AutoCAD opens it): the plan with both faces of every wall, door swings, windows, every wall's length, room
//   names and areas, and each wall seen from the front below it;
// - PDF (A3 landscape, 2 pages): page 1 the plan at a standard scale (1:50 … 1:500) with the room table and the total;
//   page 2 every wall from the front. Written here, no other program; text in Helvetica (Arabic names: see `ascii`).

import { areaMm2, len, m2, totalArea, type Home, type Wall } from "./plan";
import { WALL_H } from "./geometry3d";

export type Seg = { k: "line"; a: [number, number]; b: [number, number]; layer: string };
export type Arc = { k: "arc"; c: [number, number]; r: number; a0: number; a1: number; layer: string }; // degrees, CCW
export type Txt = { k: "text"; at: [number, number]; h: number; s: string; layer: string; center?: boolean };
export type Ent = Seg | Arc | Txt;

const n0 = (v: number) => Math.round(v * 10) / 10; // 0.1 mm is enough on paper and in AutoCAD
const fmt = (mm: number) => Math.round(mm).toLocaleString("en-US");

/** The plan: both faces of every wall (with the openings' gaps), door leaves + swings, windows, lengths, rooms. */
export function planEntities(h: Home): Ent[] {
  const out: Ent[] = [];
  const L = (a: [number, number], b: [number, number], layer: string) => out.push({ k: "line", a: [n0(a[0]), n0(a[1])], b: [n0(b[0]), n0(b[1])], layer });
  for (const w of h.walls) {
    const l = len(w), ux = (w.b[0] - w.a[0]) / l, uy = (w.b[1] - w.a[1]) / l, nx = -uy, ny = ux, t2 = w.t / 2;
    const P = (s: number, side: number): [number, number] => [w.a[0] + ux * s + nx * side * t2, w.a[1] + uy * s + ny * side * t2];
    const os = h.openings.filter((o) => o.wall === w.id).sort((a, b) => a.at - b.at);
    // faces: the wall from above, with a gap at every door and window
    const runs: [number, number][] = [];
    let s = 0;
    for (const o of os) { if (o.at > s) runs.push([s, o.at]); s = Math.max(s, o.at + o.w); }
    if (s < l) runs.push([s, l]);
    for (const [s0, s1] of runs) { L(P(s0, 1), P(s1, 1), "WALLS"); L(P(s0, -1), P(s1, -1), "WALLS"); L(P(s0, 1), P(s0, -1), "WALLS"); L(P(s1, 1), P(s1, -1), "WALLS"); }
    for (const o of os) {
      if (o.kind === "window") { for (const k of [-1, 0, 1]) L(P(o.at, k), P(o.at + o.w, k), "WINDOWS"); continue; }
      const sd = o.swing === "right" ? -1 : 1;
      const hinge = P(o.at, 0), tip: [number, number] = [hinge[0] + nx * sd * o.w, hinge[1] + ny * sd * o.w];
      L(hinge, tip, "DOORS");
      const ang = (x: number, y: number) => ((Math.atan2(y, x) * 180) / Math.PI + 360) % 360;
      const aWall = ang(ux, uy), aOpen = ang(nx * sd, ny * sd);
      // the quarter circle from the open leaf to the shut position, counter-clockwise in DXF terms
      const [a0, a1] = ((aOpen - aWall + 360) % 360) === 90 ? [aWall, aOpen] : [aOpen, aWall];
      out.push({ k: "arc", c: [n0(hinge[0]), n0(hinge[1])], r: o.w, a0: n0(a0), a1: n0(a1), layer: "DOORS" });
    }
    // the wall's length beside it, outside the faces
    const mid = P(l / 2, 1), off = 120 + t2;
    out.push({ k: "text", at: [n0(mid[0] + nx * off), n0(mid[1] + ny * off)], h: 120, s: fmt(l), layer: "DIMENSIONS", center: true });
  }
  for (const r of h.rooms) {
    const cx = r.poly.reduce((s, p) => s + p[0], 0) / r.poly.length, cy = r.poly.reduce((s, p) => s + p[1], 0) / r.poly.length;
    out.push({ k: "text", at: [n0(cx), n0(cy)], h: 200, s: r.name, layer: "ROOMS", center: true });
    out.push({ k: "text", at: [n0(cx), n0(cy + 280)], h: 150, s: `${m2(areaMm2(r.poly))} m²`, layer: "ROOMS", center: true });
  }
  return out;
}

/** Each wall from the front (seen from its left side), side by side; returns the entities and the row's width. */
export function elevationEntities(h: Home, x0 = 0, y0 = 0, gap = 1500): { ents: Ent[]; width: number } {
  const out: Ent[] = [];
  let x = x0;
  const L = (a: [number, number], b: [number, number]) => out.push({ k: "line", a: [n0(a[0]), n0(a[1])], b: [n0(b[0]), n0(b[1])], layer: "ELEVATIONS" });
  for (const w of h.walls) {
    const l = len(w), H = WALL_H;
    // outline (y grows down on paper: the floor is at y0 + H)
    const F = y0 + H;
    L([x, F], [x + l, F]); L([x + l, F], [x + l, y0]); L([x + l, y0], [x, y0]); L([x, y0], [x, F]);
    for (const o of h.openings.filter((o) => o.wall === w.id)) {
      const top = F - Math.min(H, o.sill + o.h), bot = F - o.sill;
      L([x + o.at, bot], [x + o.at + o.w, bot]); L([x + o.at + o.w, bot], [x + o.at + o.w, top]); L([x + o.at + o.w, top], [x + o.at, top]); L([x + o.at, top], [x + o.at, bot]);
      out.push({ k: "text", at: [n0(x + o.at + o.w / 2), n0((top + bot) / 2)], h: 100, s: `${o.w} × ${o.h}`, layer: "ELEVATIONS", center: true });
    }
    out.push({ k: "text", at: [n0(x + l / 2), n0(F + 260)], h: 140, s: `${wallName(h, w)} · ${fmt(l)} × ${fmt(H)}`, layer: "ELEVATIONS", center: true });
    x += l + gap;
  }
  return { ents: out, width: x - x0 - gap };
}
export const wallName = (h: Home, w: Wall) => `Wall ${h.walls.indexOf(w) + 1}`;

/** The room table: name, size, area; the total last (the sum of the rows as shown, which is the exact total). */
export function roomTable(h: Home): string[][] {
  const rows = h.rooms.map((r) => {
    const xs = r.poly.map((p) => p[0]), ys = r.poly.map((p) => p[1]);
    return [r.name, `${((Math.max(...xs) - Math.min(...xs)) / 1000).toFixed(2)} × ${((Math.max(...ys) - Math.min(...ys)) / 1000).toFixed(2)} m`, `${m2(areaMm2(r.poly))} m²`];
  });
  return [["Room", "Size", "Area"], ...rows, ["Total", "", `${m2(totalArea(h))} m²`]];
}

// ---- DXF ----------------------------------------------------------------------------------------------------------

/** Text for DXF: ASCII stays, anything else as \U+XXXX (AutoCAD shows it, Arabic included). Paper y grows down,
 *  DXF y grows up: y is flipped. */
const dxfText = (s: string) => [...s].map((c) => (c.charCodeAt(0) < 128 ? c : `\\U+${c.codePointAt(0)!.toString(16).toUpperCase().padStart(4, "0")}`)).join("");
export function homeDxf(h: Home): string {
  const plan = planEntities(h);
  const ys = plan.flatMap((e) => (e.k === "line" ? [e.a[1], e.b[1]] : e.k === "arc" ? [e.c[1] + e.r] : [e.at[1]]));
  const below = Math.max(0, ...ys) + 2500;
  const elev = elevationEntities(h, 0, below).ents;
  const lines: string[] = ["0", "SECTION", "2", "HEADER", "9", "$INSUNITS", "70", "4", "0", "ENDSEC", "0", "SECTION", "2", "ENTITIES"];
  const Y = (y: number) => n0(-y);
  for (const e of [...plan, ...elev]) {
    if (e.k === "line") lines.push("0", "LINE", "8", e.layer, "10", `${e.a[0]}`, "20", `${Y(e.a[1])}`, "30", "0", "11", `${e.b[0]}`, "21", `${Y(e.b[1])}`, "31", "0");
    else if (e.k === "arc") lines.push("0", "ARC", "8", e.layer, "10", `${e.c[0]}`, "20", `${Y(e.c[1])}`, "30", "0", "40", `${e.r}`, "50", `${n0((360 - e.a1) % 360)}`, "51", `${n0((360 - e.a0) % 360)}`);
    else lines.push("0", "TEXT", "8", e.layer, "10", `${e.at[0]}`, "20", `${Y(e.at[1])}`, "30", "0", "40", `${e.h}`, "1", dxfText(e.s), ...(e.center ? ["72", "1", "11", `${e.at[0]}`, "21", `${Y(e.at[1])}`, "31", "0"] : []));
  }
  lines.push("0", "ENDSEC", "0", "EOF");
  return lines.join("\r\n") + "\r\n";
}

// ---- PDF ----------------------------------------------------------------------------------------------------------

export const SCALES = [20, 50, 100, 200, 500];
const PT = 72 / 25.4; // points per mm of paper
const A3 = { w: 420, h: 297 }; // mm, landscape
/** The largest standard scale (1:n) at which `w × h` mm of home fits in `bw × bh` mm of paper. */
export function fitScale(w: number, h: number, bw: number, bh: number): number { return SCALES.find((s) => w / s <= bw && h / s <= bh) ?? SCALES[SCALES.length - 1]; }

/** Text for the PDF's built-in Helvetica: only plain Latin letters exist there, so other letters become "?" and the
 *  room's own name stays in the DXF and on screen. Brackets and backslashes are escaped. */
export const ascii = (s: string) => [...s.replace("m²", "m2").replace(/×/g, "x").replace(/·/g, "-")].map((c) => (c.charCodeAt(0) >= 32 && c.charCodeAt(0) < 127 ? c : "?")).join("").replace(/[\\()]/g, (c) => "\\" + c);

function pageStream(ents: Ent[], ox: number, oy: number, scale: number, extra: string[]): string {
  const k = PT / scale; // points per mm of home
  const X = (x: number) => (ox + x * k).toFixed(2), Yp = (y: number) => (A3.h * PT - (oy + y * k)).toFixed(2);
  const s: string[] = ["0.6 w 0 0 0 RG"];
  for (const e of ents) {
    if (e.k === "line") s.push(`${X(e.a[0])} ${Yp(e.a[1])} m ${X(e.b[0])} ${Yp(e.b[1])} l S`);
    else if (e.k === "arc") {
      // a polyline of 16 steps is plenty at this size
      const pts: string[] = [];
      const sweep = ((e.a1 - e.a0 + 360) % 360) || 360;
      for (let i = 0; i <= 16; i++) { const a = ((e.a0 + (sweep * i) / 16) * Math.PI) / 180; pts.push(`${X(e.c[0] + Math.cos(a) * e.r)} ${Yp(e.c[1] + Math.sin(a) * e.r)} ${i ? "l" : "m"}`); }
      s.push("0.3 w " + pts.join(" ") + " S 0.6 w");
    } else {
      const size = Math.max(5, Math.min(12, e.h * k));
      const w = ascii(e.s).length * size * 0.5;
      s.push(`BT /F1 ${size.toFixed(1)} Tf ${(Number(X(e.at[0])) - (e.center ? w / 2 : 0)).toFixed(2)} ${(Number(Yp(e.at[1])) - size / 3).toFixed(2)} Td (${ascii(e.s)}) Tj ET`);
    }
  }
  return [...s, ...extra].join("\n");
}

/** The PDF itself (bytes as a Latin-1 string: only ASCII is ever written). */
export function homePdf(h: Home): { pdf: string; scalePlan: number; scaleWalls: number } {
  const plan = planEntities(h);
  const xs = plan.flatMap((e) => (e.k === "line" ? [e.a[0], e.b[0]] : e.k === "arc" ? [e.c[0] - e.r, e.c[0] + e.r] : [e.at[0]]));
  const ys = plan.flatMap((e) => (e.k === "line" ? [e.a[1], e.b[1]] : e.k === "arc" ? [e.c[1] - e.r, e.c[1] + e.r] : [e.at[1]]));
  const [mx, my, Mx, My] = [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
  const sp = fitScale(Mx - mx, My - my, 295, 255);
  const shifted = plan.map((e) => shift(e, -mx, -my));
  const table = roomTable(h);
  const tx = 325 * PT, ty = A3.h * PT - 30 * PT;
  const tableOps = table.map((row, i) => `BT /F1 ${i === 0 || i === table.length - 1 ? 10 : 9} Tf ${tx.toFixed(2)} ${(ty - i * 16).toFixed(2)} Td (${ascii(row[0])}) Tj ET BT /F1 9 Tf ${(tx + 80).toFixed(2)} ${(ty - i * 16).toFixed(2)} Td (${ascii(row[1])}) Tj ET BT /F1 9 Tf ${(tx + 175).toFixed(2)} ${(ty - i * 16).toFixed(2)} Td (${ascii(row[2])}) Tj ET`);
  const title = [`BT /F1 14 Tf ${(20 * PT).toFixed(2)} ${(A3.h * PT - 14 * PT).toFixed(2)} Td (${ascii(h.title || "Home")} - plan, scale 1:${sp}) Tj ET`];
  const p1 = pageStream(shifted, 20 * PT, 25 * PT, sp, [...title, ...tableOps]);
  const el = elevationEntities(h, 0, 0);
  const ew = el.width, eh = WALL_H + 400;
  // walls from the front: lay the rows out for real at each scale; the largest scale whose rows fit the page wins
  const layout = (sc: number) => {
    const at: [number, number][] = [];
    let x = 0, row = 0;
    for (const w of h.walls) {
      const l = len(w);
      if (x > 0 && (x + l) / sc > 380) { x = 0; row++; }
      at.push([x, row * (eh + 12 * sc)]);
      x += l + 1500;
    }
    return { at, height: (row + 1) * (eh / sc + 12) };
  };
  void ew;
  const sw = SCALES.find((sc) => layout(sc).height <= 255 && h.walls.every((w) => len(w) / sc <= 380)) ?? 500;
  const rows: Ent[] = [];
  layout(sw).at.forEach(([x, y], i) => {
    const w = h.walls[i];
    rows.push(...elevationEntities({ ...h, walls: [w] }, x, y).ents.map((e) => (e.k === "text" && e.s.startsWith("Wall 1 ") ? { ...e, s: e.s.replace("Wall 1", wallName(h, w)) } : e)));
  });
  const p2 = pageStream(rows, 20 * PT, 25 * PT, sw, [`BT /F1 14 Tf ${(20 * PT).toFixed(2)} ${(A3.h * PT - 14 * PT).toFixed(2)} Td (${ascii(h.title || "Home")} - walls from the front, scale 1:${sw}) Tj ET`]);
  return { pdf: pdfFile([p1, p2]), scalePlan: sp, scaleWalls: sw };
}
function shift(e: Ent, dx: number, dy: number): Ent {
  if (e.k === "line") return { ...e, a: [e.a[0] + dx, e.a[1] + dy], b: [e.b[0] + dx, e.b[1] + dy] };
  if (e.k === "arc") return { ...e, c: [e.c[0] + dx, e.c[1] + dy] };
  return { ...e, at: [e.at[0] + dx, e.at[1] + dy] };
}

/** A minimal, valid PDF 1.4: catalog, pages, one font, each page with its content stream, and an exact xref. */
export function pdfFile(streams: string[]): string {
  const objs: string[] = [];
  const W = (A3.w * PT).toFixed(2), H = (A3.h * PT).toFixed(2);
  objs.push("<< /Type /Catalog /Pages 2 0 R >>");
  objs.push(`<< /Type /Pages /Kids [${streams.map((_, i) => `${4 + i * 2} 0 R`).join(" ")}] /Count ${streams.length} >>`);
  objs.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>");
  streams.forEach((s, i) => {
    objs.push(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${W} ${H}] /Resources << /Font << /F1 3 0 R >> >> /Contents ${5 + i * 2} 0 R >>`);
    objs.push(`<< /Length ${s.length} >>\nstream\n${s}\nendstream`);
  });
  let out = "%PDF-1.4\n";
  const offs: number[] = [];
  objs.forEach((o, i) => { offs.push(out.length); out += `${i + 1} 0 obj\n${o}\nendobj\n`; });
  const xref = out.length;
  out += `xref\n0 ${objs.length + 1}\n0000000000 65535 f \n` + offs.map((o) => `${String(o).padStart(10, "0")} 00000 n \n`).join("");
  out += `trailer\n<< /Size ${objs.length + 1} /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`;
  return out;
}
