// Settings → About → Open-source licences (Ali's A1 + A3, OK U1–U5, 2026-12-08). The list is made by
// scripts/licences.py and shipped inside the app (public/licences.json), so it opens with no internet.
// This file only reads it, groups it by part of the app and searches it; the screen is LicencesView.tsx.
import type { Key } from "./i18n";

export interface Part { kind: string; name: string; version: string; licence: string; url?: string; texts: string[]; safe: boolean }
export interface Licences { parts: Part[]; texts: Record<string, { name: string; text: string }> }

/** The groups in the order Ali saw them (A3): AI engine · Screens · Python helpers · App (Rust). */
export const KINDS = ["engine", "screen", "python", "skills", "rust"] as const;
export const kindKey = (k: string) => (`lic.kind.${k}`) as Key;

let cached: Promise<Licences> | null = null;
export function loadLicences(): Promise<Licences> {
  cached ??= fetch("/licences.json").then((r) => { if (!r.ok) throw new Error(String(r.status)); return r.json() as Promise<Licences>; })
    .catch((e) => { cached = null; throw e; });
  return cached;
}

const INVISIBLE = /[​-‏‪-‮⁦-⁩﻿؜­]/g;
/** Same cleaning for what Ali types and for the list: invisible marks out, one kind of space, small letters. */
export function clean(s: string): string {
  return s.normalize("NFKC").replace(INVISIBLE, "").toLowerCase().replace(/\s+/g, " ").trim();
}

/** The words to look for (every one must be found in a part's name, version or licence). */
export const words = (q: string) => clean(q).split(" ").filter(Boolean);

export function matches(p: Part, ws: string[]): boolean {
  const hay = clean(`${p.name} ${p.version} ${p.licence}`);
  return ws.every((w) => hay.includes(w));
}

/** Parts per group, each group sorted by name; with a search, only matching parts (and groups with none are empty). */
export function groups(doc: Licences, q = ""): { kind: string; parts: Part[]; total: number }[] {
  const ws = words(q);
  return KINDS.map((kind) => {
    const all = doc.parts.filter((p) => p.kind === kind);
    const parts = (ws.length ? all.filter((p) => matches(p, ws)) : all).slice().sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
    return { kind, parts, total: all.length };
  });
}

/** Pieces of `text` with the searched words marked, for the yellow highlight. Case and invisible marks don't matter. */
export function marks(text: string, q: string): { t: string; hit: boolean }[] {
  const ws = words(q);
  if (!ws.length) return [{ t: text, hit: false }];
  const low = text.toLowerCase();
  const hit = new Array(text.length).fill(false);
  for (const w of ws) for (let i = low.indexOf(w); i >= 0; i = low.indexOf(w, i + 1)) for (let k = i; k < i + w.length; k++) hit[k] = true;
  const out: { t: string; hit: boolean }[] = [];
  for (let i = 0; i < text.length; i++) {
    const last = out[out.length - 1];
    if (last && last.hit === hit[i]) last.t += text[i]; else out.push({ t: text[i], hit: hit[i] });
  }
  return out;
}

/** A licence as people read it: "Apache-2.0 OR MIT" → "Apache-2.0 or MIT". */
export const licenceText = (l: string) => l.replace(/\bOR\b/g, "or").replace(/\bAND\b/g, "and").replace(/\bWITH\b/g, "with");
