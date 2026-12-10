// Support helper (Ali's IN2 + AS2 + DS1, OK'd lines SU-U1…SU-U5, 2026-12-09; page picks_combined_1209.html).
// sidecar/support/board.py decides every rule (always-you first, 20 OKs, the morning counts) and Rust reads and
// sends Gmail only through Connections. This file only talks to them. Outside the app (preview, tests) it shows the
// agreed page's example: 40 emails yesterday = 14 answered + 11 drafts + 9 always you + 2 hard + 4 no reply.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { inTauri } from "./engine";

export type Column = "needs_you" | "drafts" | "answered" | "no_reply";
export const COLUMNS: Column[] = ["needs_you", "drafts", "answered", "no_reply"];
export type Kind = "always" | "hard" | "draft" | "approved" | "auto" | "no_reply" | "ali";
export interface SupCard {
  id: string; from: string; subject: string; body: string; at: string; column: Column; kind: Kind;
  reasons: string[]; evidence: string[]; answer: string | null; draft: string; sent_by: "ali" | "rule" | null;
  sent_text: string; ask_claude: boolean; trust: number | null;
  /** drafts by the laptop's model (board.py draft_next … draft_done); null: not for the AI */
  ai?: AiDraft | null;
}
export type AiState = "queued" | "writing" | "done" | "needs_you" | "hard" | "stopped";
export interface AiDraft { state: AiState; tries: number; reason: string }

/** What the card says about the AI's draft (null: nothing to say). The AI never sends: Send stays Ali's press. */
export function aiLine(c: SupCard): { key: "sup.ai.queued" | "sup.ai.writing" | "sup.ai.done" | "sup.ai.needs_you"; why?: string } | null {
  if (c.column !== "drafts" || !c.ai || c.sent_by) return null;
  if (c.ai.state === "queued") return { key: "sup.ai.queued" };
  if (c.ai.state === "writing") return { key: "sup.ai.writing" };
  if (c.ai.state === "done" && c.draft) return { key: "sup.ai.done" };
  if (c.ai.state === "needs_you") return { key: "sup.ai.needs_you", why: c.ai.reason };
  return null;
}
/** The AI is on this card now (queued or writing): opening it stops the AI. */
export const aiBusy = (c: SupCard) => !!c.ai && (c.ai.state === "queued" || c.ai.state === "writing");
export interface SupAnswer { id: string; name: string; text: string; keys: string[]; ok: number; alone: number; stopped: boolean }
export interface Counts { answered: number; drafts: number; always: number; hard: number; no_reply: number; emails: number }
export interface Summary { day: string; counts: Counts; waiting: { id: string; from: string; subject: string; column: Column }[]; auto: number }
export interface SupView { cards: SupCard[]; answers: SupAnswer[]; summary: Summary; gmail: "off" | "reading" | "sending" }

/** SU-U3: OKs with no edit before an approved answer may go by itself (the same number as board.py's TRUST). */
export const TRUST = 20;

/** SU-U2: an "always you" card may only move between Needs you and Drafts; a sent card stays where it is
 *  (the same rule as board.py `move`, which decides in the app). */
export function canMove(c: SupCard, to: Column): boolean {
  if (c.kind === "always" && (to === "answered" || to === "no_reply") && c.sent_by !== "ali") return false;
  if (c.column === "answered" && c.sent_by) return false;
  return c.column !== to;
}

/** DS1: yesterday's counts (the same rule as board.py `summary`); throws if they don't add up. */
export function summarize(cards: SupCard[], day: string): Summary {
  const n: Counts = { answered: 0, drafts: 0, always: 0, hard: 0, no_reply: 0, emails: 0 };
  const mine = cards.filter((c) => c.at.slice(0, 10) === day);
  for (const c of mine) {
    if (c.column === "needs_you") n[c.kind === "always" ? "always" : "hard"]++;
    else n[c.column]++;
  }
  n.emails = mine.length;
  if (n.answered + n.drafts + n.always + n.hard + n.no_reply !== n.emails) throw new Error("summary does not add up");
  return { day, counts: n, waiting: cards.filter((c) => c.column === "needs_you" || c.column === "drafts").map(({ id, from, subject, column }) => ({ id, from, subject, column })), auto: mine.filter((c) => c.sent_by === "rule").length };
}

/** The 08:00 card shows from 08:00 local time, for yesterday, until Ali hides it for the day. */
export const morningDue = (now: Date) => now.getHours() >= 8;
export function dayOf(d: Date): string { return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`; }
export function yesterdayOf(today: string): string {
  const [y, m, d] = today.split("-").map(Number);
  return dayOf(new Date(y, m - 1, d - 1));
}

// ---------------------------------------------------------------------------------------------- preview (example)
const Y = "2026-12-09";
function mk(i: number, from: string, subject: string, column: Column, kind: Kind, extra: Partial<SupCard> = {}): SupCard {
  return { id: "p" + i, from, subject, body: subject, at: `${Y}T${String(8 + (i % 10)).padStart(2, "0")}:${String((i * 7) % 60).padStart(2, "0")}`, column, kind,
    reasons: [], evidence: [], answer: null, draft: "", sent_by: null, sent_text: "", ask_claude: false, trust: null, ...extra };
}
const NAMES = ["Nour A.", "Karim T.", "Laila S.", "Youssef B.", "Dina F.", "Ahmed S.", "Rana M.", "Tarek G.", "Salma H.", "Mostafa E.", "Heba N.", "Ziad K."];
function previewCards(): SupCard[] {
  const c: SupCard[] = [];
  let i = 0;
  const nm = () => NAMES[i % NAMES.length];
  // Needs you: 9 always you + 2 hard
  c.push(mk(i++, "Mona K.", "I was charged twice this month", "needs_you", "always", { reasons: ["money"], evidence: ["charged twice"] }));
  c.push(mk(i++, "Hany R.", "This app is a joke!!! 😡", "needs_you", "always", { reasons: ["angry"], evidence: ["angry emoji", "!!!"] }));
  const always: [string, string][] = [["Please delete all my data", "privacy"], ["Refund my yearly plan", "money"], ["I can't log in to my account", "account"],
    ["عايز فلوسي ترجع", "money"], ["Who can see my budgets?", "privacy"], ["حسابي اتقفل فجأة", "account"], ["Cancel my subscription please", "money"]];
  for (const [s, r] of always) c.push(mk(i++, nm(), s, "needs_you", "always", { reasons: [r] }));
  c.push(mk(i++, nm(), "The widget shows yesterday's tasks after midnight", "needs_you", "hard", { ask_claude: true }));
  c.push(mk(i++, nm(), "Sync between my two phones skips some reminders", "needs_you", "hard", { ask_claude: true }));
  // Drafts: 11
  c.push(mk(i++, "Omar H.", "The budget screen is empty after the update", "drafts", "draft", { draft: "Sorry about that, Omar. Please pull down on the budget screen to refresh it; your budgets are safe.", ai: { state: "done", tries: 1, reason: "" } }));
  c.push(mk(i++, nm(), "How do I turn on dark mode?", "drafts", "approved", { answer: "a2", trust: 12, draft: "Settings → Look → Dark. It follows your phone if you choose Automatic." }));
  const drafts = ["Can I share a list with my wife?", "Where is the weekly habits chart?", "ازاي اضيف ليستة جديدة؟", "Does the widget work on Android 14?",
    "Can I set a reminder 2 days before a task?", "Is there a Turkish version?", "How do I change the first day of the week?", "ممكن اغير لون التطبيق؟", "Can I export my tasks to Excel?"];
  // the AI's drafts (checked by code before Ali sees them): one being written, one waiting for a free laptop, one
  // that failed the check twice, the rest written and checked
  const ai = (state: AiState, reason = ""): AiDraft => ({ state, tries: state === "needs_you" ? 2 : 1, reason });
  const aiDrafts: [string, AiDraft, string][] = [
    ["Can I share a list with my wife?", ai("writing"), ""],
    ["Where is the weekly habits chart?", ai("done"), "The weekly chart is under Habits, then Week. 🙂"],
    ["ازاي اضيف ليستة جديدة؟", ai("done"), "دوس على + تحت، وبعدين ليستة جديدة."],
    ["Does the widget work on Android 14?", ai("needs_you", "it wrote numbers that are not in the email (15)"), ""],
    ["Can I set a reminder 2 days before a task?", ai("queued"), ""],
    ["Is there a Turkish version?", ai("done"), "Not yet. Attune is in English and Arabic for now; we'll tell you when Turkish comes."],
    ["How do I change the first day of the week?", ai("done"), "Open Settings, then Calendar, then First day of the week."],
    ["ممكن اغير لون التطبيق؟", ai("done"), "أيوه، من الإعدادات ← المظهر تقدر تختار اللون."],
    ["Can I export my tasks to Excel?", ai("queued"), ""],
  ];
  if (aiDrafts.length !== drafts.length) throw new Error("preview drafts");
  for (const [s, a, d] of aiDrafts) c.push(mk(i++, nm(), s, "drafts", "draft", { draft: d, ai: a }));
  // Answered: 14 (1 approved by Ali, 13 more)
  c.push(mk(i++, "Sara M.", "How do I move a task to tomorrow?", "answered", "approved", { answer: "a1", trust: 7, sent_by: "ali", sent_text: "Press and hold the task, then choose Tomorrow." }));
  // 5 answered with the approved "Add a list" (same question), 8 answered by Ali from a draft
  for (let k = 0; k < 13; k++) c.push(mk(i++, nm(), k < 5 ? "How do I add a new list?" : ["Where are the settings?", "ازاي امسح مهمة؟", "Can I use it offline?", "Is there a Turkish version?"][k % 4], "answered", k < 5 ? "approved" : "draft",
    { sent_by: "ali", sent_text: "…", answer: k < 5 ? "a3" : null }));
  // No reply needed: 4
  for (const [f, s] of [["noreply@play.google.com", "Your review was posted"], ["Laila S.", "Thanks!"], ["Karim T.", "Automatic reply: Help"], ["Dina F.", "شكرا جزيلا 🙏"]])
    c.push(mk(i++, f, s, "no_reply", "no_reply"));
  return c;
}
const previewAnswers = (): SupAnswer[] => [
  { id: "a1", name: "Move a task", text: "Press and hold the task, then choose Tomorrow.", keys: ["how do i move a task to tomorrow"], ok: 7, alone: 0, stopped: false },
  { id: "a2", name: "Dark mode", text: "Settings → Look → Dark. It follows your phone if you choose Automatic.", keys: ["how do i turn on dark mode"], ok: 12, alone: 0, stopped: false },
  { id: "a3", name: "Add a list", text: "Press + at the bottom, then New list.", keys: ["how do i add a new list"], ok: 20, alone: 3, stopped: false },
];
const empty = typeof location !== "undefined" && new URLSearchParams(location.search).get("support") === "empty";
let pv: { cards: SupCard[]; answers: SupAnswer[] } | null = null;
const preview = () => (pv ??= empty ? { cards: [], answers: [] } : { cards: previewCards(), answers: previewAnswers() });
const previewView = (): SupView => ({ cards: preview().cards, answers: preview().answers, summary: summarize(preview().cards, Y), gmail: empty ? "off" : "reading" });
/** for tests: start the example again */
export function resetPreview() { pv = null; }

// ---------------------------------------------------------------------------------------------- calls
export async function supView(today: string): Promise<SupView> {
  if (inTauri()) return invoke<SupView>("support_view", { today });
  return previewView();
}
export async function supFetch(today: string): Promise<number> {
  if (inTauri()) return invoke<number>("support_fetch", { today });
  throw empty ? "gmail_not_connected" : "gmail_sign_in_not_built";
}
export async function supMove(id: string, to: Column): Promise<void> {
  if (inTauri()) { await invoke("support_move", { id, to }); return; }
  const c = preview().cards.find((x) => x.id === id);
  if (!c) throw "no_card";
  if (!canMove(c, to)) throw c.kind === "always" ? "always_you" : "already_sent";
  c.column = to;
}
/** Send · Edit · Don't send. Outside the app it only shows what would happen; nothing is ever sent from a preview. */
export async function supDecide(id: string, act: "send" | "edit" | "dont", text: string | null, today: string): Promise<void> {
  if (inTauri()) { await invoke("support_decide", { id, act, text, today }); return; }
  const c = preview().cards.find((x) => x.id === id);
  if (!c) throw "no_card";
  const a = preview().answers.find((x) => x.id === c.answer);
  if (act === "dont") { if (a) a.ok = 0; c.column = "needs_you"; c.draft = ""; if (c.kind !== "always" && c.kind !== "hard") c.kind = "ali"; return; }
  throw "sending_off"; // the example's Gmail is reading only (as on the agreed page)
}
/** The laptop's model finished a draft (Rust says so): the board loads again. */
export async function onSupChanged(cb: () => void): Promise<() => void> {
  if (inTauri()) return listen("support_changed", () => cb());
  return () => {};
}
/** Ali opened a card: the AI stops writing it (he writes it, or asks again with "Write a draft with the AI"). */
export async function supOpen(id: string): Promise<void> {
  if (inTauri()) { await invoke("support_open", { id }); return; }
  const c = preview().cards.find((x) => x.id === id);
  if (c && aiBusy(c)) c.ai = { ...c.ai!, state: "stopped" };
}
/** "Write a draft with the AI": queued; the laptop's model writes it when the engine is free. */
export async function supDraft(id: string): Promise<void> {
  if (inTauri()) { await invoke("support_draft", { id }); return; }
  const c = preview().cards.find((x) => x.id === id);
  if (!c || c.column !== "drafts" || c.kind !== "draft") throw "not_a_draft";
  c.ai = { state: "queued", tries: 0, reason: "" };
  c.draft = "";
}
export async function supStop(id: string, on: boolean): Promise<void> {
  if (inTauri()) { await invoke("support_stop", { id, on }); return; }
  const a = preview().answers.find((x) => x.id === id);
  if (a) a.stopped = on;
}
export async function supApprove(id: string, name: string): Promise<void> {
  if (inTauri()) { await invoke("support_approve", { id, name }); return; }
  throw "send_it_first";
}
