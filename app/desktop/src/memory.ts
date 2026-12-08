// Talks to the Rust memory store (src-tauri/src/memory_store.rs, M-U3: the Memory screen). Outside the
// app (browser previews and screenshots) a clearly labelled preview list is used, with Ali's examples
// from the approved mock-up (M1 list).
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface Fact { id: number; group: string; text: string; source: string; created_ms: number; updated_ms: number }
export interface MemoryView { facts: Fact[]; trash: Fact[]; total: number }
export const GROUPS = ["prices", "clients", "companies", "people", "preferences", "other"] as const;

const day = (d: string) => Date.parse(d + "T10:00:00");
let preview: { facts: Fact[]; trash: Fact[]; next: number } = {
  next: 5,
  trash: [],
  facts: [
    { id: 1, group: "preferences", text: "Tea, not coffee", source: "chat", created_ms: day("2026-11-20"), updated_ms: day("2026-11-20") },
    { id: 2, group: "clients", text: "Al-Sayer Group: pays in 30 days, wants Arabic quotes", source: "ali", created_ms: day("2026-11-28"), updated_ms: day("2026-11-28") },
    { id: 3, group: "prices", text: "Day rate LTM 1100 in Kuwait: 1,200 KWD", source: "chat", created_ms: day("2026-12-02"), updated_ms: day("2026-12-02") },
    { id: 4, group: "companies", text: "Adrighem and Aldibiki: 150 employees, cranes 20–500 t", source: "ali", created_ms: day("2026-11-15"), updated_ms: day("2026-11-15") },
  ],
};

/** The same "every word" search Rust makes (lower case, spaces ignored), only for the preview. */
const has = (f: Fact, q: string) => q.toLowerCase().split(/\s+/).filter(Boolean).every((w) => f.text.toLowerCase().includes(w));

export async function memoryList(query: string): Promise<MemoryView> {
  if (inTauri()) return invoke<MemoryView>("memory_list", { query });
  const facts = preview.facts.filter((f) => has(f, query)).sort((a, b) => b.updated_ms - a.updated_ms || b.id - a.id);
  return { facts, trash: [...preview.trash].reverse(), total: preview.facts.length };
}
/** Errors come back as short codes: empty, long, secret:<kind>, same, full, not_found, disk. */
export async function memoryAdd(group: string, text: string): Promise<void> {
  if (inTauri()) return invoke("memory_add", { group, text });
  if (!text.trim()) throw "empty";
  if (/password|باسورد|كلمة السر|\bpin\b/i.test(text)) throw "secret:password";
  preview.facts.push({ id: preview.next++, group, text: text.trim(), source: "ali", created_ms: Date.now(), updated_ms: Date.now() });
}
export async function memoryEdit(id: number, group: string, text: string): Promise<void> {
  if (inTauri()) return invoke("memory_edit", { id, group, text });
  if (!text.trim()) throw "empty";
  preview.facts = preview.facts.map((f) => (f.id === id ? { ...f, group, text: text.trim(), updated_ms: Date.now() } : f));
}
/** Delete = to the trash (Undo puts it back). */
export async function memoryDelete(ids: number[]): Promise<void> {
  if (inTauri()) return invoke("memory_delete", { ids });
  preview.trash.push(...preview.facts.filter((f) => ids.includes(f.id)));
  preview.facts = preview.facts.filter((f) => !ids.includes(f.id));
}
export async function memoryRestore(id: number): Promise<void> {
  if (inTauri()) return invoke("memory_restore", { id });
  const f = preview.trash.find((x) => x.id === id);
  if (f) { preview.trash = preview.trash.filter((x) => x.id !== id); preview.facts.push(f); }
}
/** Empty the trash for good (the screen asks first). */
export async function memoryEmptyTrash(): Promise<number> {
  if (inTauri()) return invoke<number>("memory_empty_trash");
  const n = preview.trash.length;
  preview.trash = [];
  return n;
}
