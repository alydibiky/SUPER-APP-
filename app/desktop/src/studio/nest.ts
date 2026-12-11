// Design studio (KC2): the parts placed on sheets, by code. Guillotine rows ("shelves"): first fit, biggest first,
// with the saw's width between parts and a trimmed edge around each sheet. Wood-grain materials keep their length
// along the sheet's length (never turned); plain ones may turn. A part too big for a sheet is said, never dropped.
import { material, sheetOf, type Part } from "./units";

export interface Sheet { material: string; L: number; W: number; places: Place[] }
export interface Place { part: number; x: number; y: number; l: number; w: number; turned: boolean }
export interface Nest { sheets: Sheet[]; tooBig: number[] }
export const SHEET = { L: 2440, W: 1220 };
export const KERF = 4;   // saw width, mm
export const TRIM = 10;  // trimmed off each sheet edge, mm

/** All parts of one material on as few sheets as this method finds; `index` = each part's place in the input list.
 *  Each material uses the sheet it is sold in (`sheetOf`); `L`/`W` override it for every material (tests). */
export function nest(parts: Part[], Lall?: number, Wall?: number): Nest {
  const out: Nest = { sheets: [], tooBig: [] };
  const byMat = new Map<string, number[]>();
  parts.forEach((p, i) => { const k = p.material; byMat.set(k, [...(byMat.get(k) ?? []), i]); });
  for (const [mat, idx] of [...byMat.entries()].sort((a, b) => a[0].localeCompare(b[0]))) {
    const grain = material(mat).grain;
    const L = Lall ?? sheetOf(mat).L, W = Wall ?? sheetOf(mat).W;
    const usableL = L - 2 * TRIM, usableW = W - 2 * TRIM;
    // orient each part: grain → length along the sheet's length; plain → the longer side along it
    const items = idx.map((i) => {
      const p = parts[i];
      let l = p.l, w = p.w, turned = false;
      if (!grain && w > l) { [l, w] = [w, l]; turned = true; }
      if (!grain && (l > usableL || w > usableW) && w <= usableL && l <= usableW) { [l, w] = [w, l]; turned = !turned; }
      return { i, l, w, turned };
    });
    const fits = items.filter((it) => it.l <= usableL && it.w <= usableW);
    for (const it of items) if (!fits.includes(it)) out.tooBig.push(it.i);
    fits.sort((a, b) => b.w - a.w || b.l - a.l || a.i - b.i);
    type Row = { y: number; h: number; x: number };
    const sheets: { s: Sheet; rows: Row[]; top: number }[] = [];
    for (const it of fits) {
      let placed = false;
      for (const sh of sheets) {
        for (const r of sh.rows) {
          if (it.w <= r.h && r.x + it.l <= TRIM + usableL) {
            sh.s.places.push({ part: it.i, x: r.x, y: r.y, l: it.l, w: it.w, turned: it.turned });
            r.x += it.l + KERF; placed = true; break;
          }
        }
        if (placed) break;
        if (sh.top + it.w <= TRIM + usableW) {
          sh.rows.push({ y: sh.top, h: it.w, x: TRIM + it.l + KERF });
          sh.s.places.push({ part: it.i, x: TRIM, y: sh.top, l: it.l, w: it.w, turned: it.turned });
          sh.top += it.w + KERF; placed = true; break;
        }
      }
      if (!placed) {
        const s: Sheet = { material: mat, L, W, places: [{ part: it.i, x: TRIM, y: TRIM, l: it.l, w: it.w, turned: it.turned }] };
        sheets.push({ s, rows: [{ y: TRIM, h: it.w, x: TRIM + it.l + KERF }], top: TRIM + it.w + KERF });
      }
    }
    out.sheets.push(...sheets.map((x) => x.s));
  }
  return out;
}

/** The check (separate from the method): every part once, on a sheet of its own material, inside the trimmed
 *  edge, not overlapping another part or its saw line, the right size (turned only when allowed). */
export function nestProblems(parts: Part[], n: Nest, sized = false): string[] {
  const p: string[] = [];
  const seen = new Map<number, number>();
  for (const s of n.sheets) {
    for (const a of s.places) {
      seen.set(a.part, (seen.get(a.part) ?? 0) + 1);
      const part = parts[a.part];
      if (!part) { p.push(`unknown part ${a.part}`); continue; }
      if (part.material !== s.material) p.push(`part ${a.part} on the wrong material`);
      if (!sized && (s.L !== sheetOf(s.material).L || s.W !== sheetOf(s.material).W)) p.push(`sheet ${s.material} is not the size it is sold in`);
      const same = a.l === part.l && a.w === part.w, turned = a.l === part.w && a.w === part.l;
      if (!same && !turned) p.push(`part ${a.part} wrong size`);
      if (turned && !same && material(part.material).grain) p.push(`part ${a.part} turned against the grain`);
      if (a.x < TRIM || a.y < TRIM || a.x + a.l > s.L - TRIM || a.y + a.w > s.W - TRIM) p.push(`part ${a.part} outside the sheet`);
    }
    for (let i = 0; i < s.places.length; i++) for (let j = i + 1; j < s.places.length; j++) {
      const a = s.places[i], b = s.places[j];
      const apart = a.x + a.l + KERF <= b.x || b.x + b.l + KERF <= a.x || a.y + a.w + KERF <= b.y || b.y + b.w + KERF <= a.y;
      if (!apart) p.push(`parts ${a.part} and ${b.part} overlap`);
    }
  }
  for (const i of n.tooBig) seen.set(i, (seen.get(i) ?? 0) + 1);
  parts.forEach((_, i) => { const c = seen.get(i) ?? 0; if (c !== 1) p.push(`part ${i} placed ${c} times`); });
  return p;
}

/** How much of the sheets the parts use (percent, whole number). */
export function usedPercent(n: Nest): number {
  if (!n.sheets.length) return 0;
  const used = n.sheets.reduce((a, s) => a + s.places.reduce((b, x) => b + x.l * x.w, 0), 0);
  const total = n.sheets.reduce((a, s) => a + s.L * s.W, 0);
  return Math.round((used / total) * 100);
}
