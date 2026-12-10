// The Attune link (Ali's W3 + H1 + P1 + A3, OK'd lines AT-U1…AT-U6, 2026-12-09). Rust (attune_link.rs) decides every
// rule and checks every sum; this file only talks to it. Outside the app it shows the agreed page's example:
// 4 asks = 1 budget + 3 receipts (1,250 + 2,370 + 480 = 4,100 EGP); 6,200 + 4,100 = 10,300; 12,000 − 10,300 = 1,700.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { inTauri } from "./engine";

export type TaskRule = "by_themselves" | "ask" | "off";
export type MoneyRule = "ask" | "off";
export interface Rules { on: boolean; tasks: TaskRule; budgets: MoneyRule; receipts: MoneyRule }
export interface AtMsg { v: 1; kind: "task" | "budget" | "receipt" | "ask_model"; id: string; made: number; body: Record<string, unknown>; approved_by?: "rule" | "ali" }
export interface Ask { msg: AtMsg; state: "asking"; photo?: string; send_photo: boolean }
/** A question from Attune for the laptop's model (newest first in the view); each id answered once. */
export interface AtQuestion { id: string; question: string; got: number; state: "waiting" | "writing" | "answered" | "failed"; answer: string; asks: number; wait: string; answered: number | null }
export interface AtView {
  rules: Rules; asks: Ask[]; ready: number; delivered: number; counts: { tasks: number; budgets: number; receipts: number };
  questions?: AtQuestion[]; answered?: number; waiting?: number;
}
/** The line a question shows: its answer, or why it is still waiting. */
export function qState(q: AtQuestion): "at.q.writing" | "at.q.waiting" | "at.q.answered" | "at.q.failed" {
  if (q.state === "answered") return "at.q.answered";
  if (q.state === "failed") return "at.q.failed";
  return q.state === "writing" ? "at.q.writing" : "at.q.waiting";
}

/** "1,250.00" → 125000 piastres (the amounts Rust wrote; never floating point). */
export function piastres(s: string): number {
  const m = /^(-?)([\d,]+)\.(\d{2})$/.exec(s.trim());
  if (!m) throw new Error("not an amount: " + s);
  return (m[1] ? -1 : 1) * (Number(m[2].replace(/,/g, "")) * 100 + Number(m[3]));
}
/** 125000 → "1,250" (whole pounds) or "1,250.50" */
export function money(p: number): string {
  const neg = p < 0, a = Math.abs(p), i = Math.floor(a / 100), f = a % 100;
  return (neg ? "−" : "") + i.toLocaleString("en-US") + (f ? "." + String(f).padStart(2, "0") : "");
}
export interface BudgetBody { name: string; total: string; spent_before: string; receipts: { label: string; amount: string }[]; spent_now: string; left: string }
/** The same check as Rust's `check_budget` (the screen never shows a card whose numbers don't add up). */
export function addsUp(b: BudgetBody): boolean {
  const now = b.receipts.reduce((s, r) => s + piastres(r.amount), piastres(b.spent_before));
  return now === piastres(b.spent_now) && piastres(b.total) - now === piastres(b.left);
}

const BUDGET: BudgetBody = { name: "Site materials (Dec)", total: "12,000.00", spent_before: "6,200.00",
  receipts: [{ label: "Diesel, Sokhna site", amount: "1,250.00" }, { label: "Safety shoes ×4", amount: "2,370.00" }, { label: "Lunch for the crew", amount: "480.00" }],
  spent_now: "10,300.00", left: "1,700.00" };
const previewAsks = (): Ask[] => [
  { msg: { v: 1, kind: "receipt", id: "r-3", made: 2, body: { label: "Safety shoes ×4", amount: "2,370.00", currency: "EGP", budget: "Site materials", photo: false } }, state: "asking", photo: "Phone/2026-12-09 Sokhna/02 receipt.jpg", send_photo: false },
  { msg: { v: 1, kind: "receipt", id: "r-2", made: 3, body: { label: "Diesel, Sokhna site", amount: "1,250.00", currency: "EGP", budget: "Site materials", photo: false } }, state: "asking", photo: "Phone/2026-12-09 Sokhna/01 receipt.jpg", send_photo: false },
  { msg: { v: 1, kind: "receipt", id: "r-4", made: 4, body: { label: "Lunch for the crew", amount: "480.00", currency: "EGP", budget: "Site materials", photo: false } }, state: "asking", photo: "Phone/2026-12-09 Sokhna/03 receipt.jpg", send_photo: false },
  { msg: { v: 1, kind: "budget", id: "b-5", made: 5, body: { ...BUDGET, currency: "EGP" } }, state: "asking", send_photo: false },
];
// 4 questions from Attune: 3 answered by the laptop's model + 1 waiting (the laptop was busy)
const previewQs = (): AtQuestion[] => [
  { id: "q-4", question: "اكتبلي رسالة لمهندس سمير عن ميعاد المعاينة", got: 4, state: "waiting", answer: "", asks: 0, wait: "busy", answered: null },
  { id: "q-3", question: "What's the difference between a crane and a hoist?", got: 3, state: "answered", answer: "A crane lifts and moves a load sideways; a hoist only lifts it up and down.", asks: 1, wait: "", answered: 3 },
  { id: "q-2", question: "عايز فكرة لعشا سريع النهارده", got: 2, state: "answered", answer: "مكرونة بالصلصة والتونة: ربع ساعة وجاهزة.", asks: 1, wait: "", answered: 2 },
  { id: "q-1", question: "Give me 3 tips for a toolbox talk 🦺", got: 1, state: "answered", answer: "1. Keep it short. 2. Use a real job from this week. 3. Ask the crew one question.", asks: 1, wait: "", answered: 1 },
];
let pv: AtView | null = null;
const preview = (): AtView => (pv ??= { rules: { on: true, tasks: "by_themselves", budgets: "ask", receipts: "ask" }, asks: previewAsks(), ready: 0, delivered: 5, counts: { tasks: 5, budgets: 1, receipts: 3 },
  questions: previewQs(), answered: 3, waiting: 1 });
export function resetPreview() { pv = null; }

/** The laptop's model answered an Attune question (Rust says so). */
export async function onAtChanged(cb: () => void): Promise<() => void> {
  if (inTauri()) return listen("attune_changed", () => cb());
  return () => {};
}
export async function atView(): Promise<AtView> { return inTauri() ? invoke<AtView>("attune_view") : structuredClone(preview()); }
export async function atRules(rules: Rules): Promise<AtView> {
  if (inTauri()) return invoke<AtView>("attune_rules", { rules });
  preview().rules = { ...rules };
  return structuredClone(preview());
}
/** Ali's Send / Not now on an ask card; `photo` = "send the photo too". Nothing leaves a preview. */
export async function atAnswer(id: string, yes: boolean, photo: boolean): Promise<AtView> {
  if (inTauri()) return invoke<AtView>("attune_answer", { id, yes, photo });
  const v = preview();
  if (!v.rules.on && yes) throw "link_off";
  v.asks = v.asks.filter((a) => a.msg.id !== id);
  if (yes) v.ready++;
  return structuredClone(v);
}
