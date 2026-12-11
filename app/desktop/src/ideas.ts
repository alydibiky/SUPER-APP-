// Idea inbox ↔ the laptop (src-tauri/src/ideas_desk.rs: the checks, the store, tags cleaned, a task = a reminder
// through Automations). Outside the app a small stand-in keeps three sample ideas in memory.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface Idea { id: string; text: string; tags: string[]; link: string; photo: string; made: string; task?: { at: string; text: string } | null }

const pv: Idea[] = [
  { id: "i3", text: "Photo: Liebherr LTM 1300 at the Sokhna site", tags: ["cranes", "site"], link: "", photo: "", made: "2026-12-10T08:00:00Z" },
  { id: "i2", text: "Turkish: learn numbers 6–10 next", tags: ["learn"], link: "", photo: "", made: "2026-12-09T08:00:00Z" },
  { id: "i1", text: "A second crane yard in 6th October", tags: ["business", "yard"], link: "", photo: "", made: "2026-12-08T08:00:00Z" },
];
export async function ideasList(): Promise<Idea[]> {
  if (inTauri()) return (await invoke<Idea[]>("ideas_list")).reverse(); // newest first
  return [...pv];
}
export async function ideasAdd(text: string, link: string, tags: string[], photoB64?: string): Promise<Idea> {
  if (inTauri()) return invoke<Idea>("ideas_add", { text, link, tags, photoB64: photoB64 ?? null });
  if (!text.trim() && !link.trim() && !photoB64) throw "empty";
  const i: Idea = { id: `i${pv.length + 1}`, text: text.trim(), tags, link, photo: "", made: new Date().toISOString() };
  pv.unshift(i); return i;
}
export async function ideasSuggest(text: string): Promise<string[]> {
  if (inTauri()) return invoke<string[]>("ideas_suggest", { text });
  return /crane|ونش|vinç/i.test(text) ? ["cranes"] : /learn|turkish/i.test(text) ? ["learn"] : ["ideas"];
}
export const ideasTags = (id: string, tags: string[]) => (inTauri() ? invoke<void>("ideas_tags", { id, tags }) : Promise.resolve(void (pv.find((i) => i.id === id)!.tags = tags)));
export const ideasDelete = (id: string) => (inTauri() ? invoke<void>("ideas_delete", { id }) : Promise.resolve(void pv.splice(pv.findIndex((i) => i.id === id), 1)));
export const ideasTask = (id: string, at: string, text: string) => (inTauri() ? invoke<void>("ideas_task", { id, at, text }) : Promise.resolve(void (pv.find((i) => i.id === id)!.task = { at, text })));
export const ideasPhoto = (name: string) => (inTauri() ? invoke<string | null>("ideas_photo", { name }) : Promise.resolve(null));

/** Find by any word, in text or tags; Arabic letter forms, Turkish letters and case don't matter (IB1). */
export function fold(s: string): string {
  return s.normalize("NFKD").replace(/[̀-ًͯ-ٟـ‎‏]/g, "").replace(/[أإآ]/g, "ا").replace(/ى/g, "ي").replace(/ة/g, "ه")
    .replace(/ı/g, "i").toLowerCase();
}
export function matches(i: Idea, q: string): boolean {
  const hay = fold([i.text, i.link, ...i.tags].join(" "));
  return fold(q).split(/\s+/).filter(Boolean).every((w) => hay.includes(w));
}
