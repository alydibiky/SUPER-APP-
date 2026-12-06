// L (Ali's OK L-U1–L-U5, 2026-12-06): Ali's corrections. Rust keeps them (src-tauri/src/corrections_store.rs),
// on this laptop only and in the backups. Outside the app (previews, screenshots) a clearly labelled stand-in
// list plays Ali's example from the combined page: the Grove GMK 900 day rate.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface Correction {
  id: number; question: string; wrong: string; right: string; on: boolean;
  created_ms: number; updated_ms: number; used: number; last_used_ms: number;
  /** L-U4: "" (not yet) | pass | fail | no_answer */
  check: string; check_ms: number; check_answer: string;
}
export interface CorrectionsView { items: Correction[]; checked_with: string; now_with: string }

const day = (d: string) => Date.parse(d + "T10:00:00");
let preview: { items: Correction[]; trash: Correction[]; next: number; checked_with: string } = { items: [], trash: [], next: 1, checked_with: "" };
const PREVIEW_WITH = "0.1.0 · brain, jais";
/** Preview only: Ali's corrections as the screenshots show them (a few, with their test results). */
export function previewSeed(): void {
  preview = {
    next: 4, trash: [], checked_with: PREVIEW_WITH,
    items: [
      { id: 3, question: "What's the Grove GMK 900 day rate in Kuwait?", wrong: "The Grove GMK 900 day rate in Kuwait is 1,200 KWD.", right: "850.5 KWD per day, from the Al-Sayer quote of 2 Dec", on: true, created_ms: day("2026-12-03"), updated_ms: day("2026-12-03"), used: 4, last_used_ms: day("2026-12-05"), check: "pass", check_ms: day("2026-12-05"), check_answer: "850.5 KWD per day." },
      { id: 2, question: "Who signs the KOC lifting permit?", wrong: "The crane driver signs it.", right: "The site safety officer signs it, never the driver", on: true, created_ms: day("2026-11-29"), updated_ms: day("2026-11-29"), used: 1, last_used_ms: day("2026-12-01"), check: "fail", check_ms: day("2026-12-05"), check_answer: "The crane driver signs the permit." },
      { id: 1, question: "كام يوم تصريح KOC؟", wrong: "3 أيام", right: "10 أيام عمل", on: false, created_ms: day("2026-11-20"), updated_ms: day("2026-11-20"), used: 0, last_used_ms: 0, check: "", check_ms: 0, check_answer: "" },
    ],
  };
}
/** Preview only: the corrections saved so far (the chat stand-in answers with them). */
export const previewCorrections = () => preview.items.filter((c) => c.on);

export async function correctionsList(): Promise<CorrectionsView> {
  if (inTauri()) return invoke<CorrectionsView>("corrections_list");
  const items = [...preview.items].sort((a, b) => b.updated_ms - a.updated_ms || b.id - a.id);
  return { items, checked_with: preview.checked_with, now_with: PREVIEW_WITH };
}
/** L-U1 "Save correction". Errors come back as short codes: empty, long, secret:<kind>, full, disk. */
export async function correctionAdd(question: string, wrong: string, right: string): Promise<number> {
  if (inTauri()) return invoke<number>("correction_add", { question, wrong, right });
  if (!right.trim() || !question.trim()) throw "empty";
  if (right.trim().length > 2000) throw "long";
  if (/password|باسورد|كلمة السر|\bpin\b|\b(?:\d[ -]?){13,19}\b/i.test(right)) throw "secret:password";
  const same = preview.items.find((c) => c.question.trim() === question.trim() && c.right.trim() === right.trim());
  if (same) return same.id;
  const now = Date.now();
  const id = preview.next++;
  preview.items.push({ id, question: question.trim(), wrong: wrong.trim().slice(0, 2000), right: right.trim(), on: true, created_ms: now, updated_ms: now, used: 0, last_used_ms: 0, check: "", check_ms: 0, check_answer: "" });
  return id;
}
export async function correctionEdit(id: number, question: string, right: string): Promise<void> {
  if (inTauri()) return invoke("correction_edit", { id, question, right });
  if (!right.trim() || !question.trim()) throw "empty";
  preview.items = preview.items.map((c) => (c.id === id ? { ...c, question: question.trim(), right: right.trim(), updated_ms: Date.now(), check: "", check_answer: "" } : c));
}
export async function correctionOn(id: number, on: boolean): Promise<void> {
  if (inTauri()) return invoke("correction_on", { id, on });
  preview.items = preview.items.map((c) => (c.id === id ? { ...c, on } : c));
}
/** Delete = to the trash (Undo puts it back). */
export async function correctionDelete(id: number): Promise<void> {
  if (inTauri()) return invoke("correction_delete", { id });
  preview.trash.push(...preview.items.filter((c) => c.id === id));
  preview.items = preview.items.filter((c) => c.id !== id);
}
export async function correctionRestore(id: number): Promise<void> {
  if (inTauri()) return invoke("correction_restore", { id });
  const c = preview.trash.find((x) => x.id === id);
  if (c) { preview.trash = preview.trash.filter((x) => x.id !== id); preview.items.push(c); }
}
/** L-U4: every switched-on correction asked again → [passed, failed, not run]. */
export async function correctionsRecheck(): Promise<[number, number, number]> {
  if (inTauri()) return invoke<[number, number, number]>("corrections_recheck");
  await new Promise((r) => setTimeout(r, 600));
  const now = Date.now();
  preview.items = preview.items.map((c) => (c.on ? { ...c, check: c.id === 2 ? "fail" : "pass", check_ms: now } : c));
  preview.checked_with = PREVIEW_WITH;
  const on = preview.items.filter((c) => c.on);
  return [on.filter((c) => c.check === "pass").length, on.filter((c) => c.check === "fail").length, 0];
}

// screenshots fill the stand-in list from the page (never in the app)
if (!inTauri() && typeof window !== "undefined") (window as unknown as { __previewCorrSeed?: typeof previewSeed }).__previewCorrSeed = previewSeed;
