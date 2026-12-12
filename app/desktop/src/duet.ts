// The assistant that writes first (DU-U1…U9): what the screen reads and the buttons it presses. In the browser
// preview (no laptop app) it shows Ali's sample from the combined page and the buttons work on that sample.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface Notice {
  id: string; source: string; key: string; kind: string; who: string; title: string; detail: string; open: string;
  days?: number | null; urgent: boolean; prepared?: { kind: string; title: string; detail: string } | null;
  made_ms: number; state: string; at_ms: number; opened: boolean; by_rule: string;
}
export interface Rule { id: string; by: "you" | "learned"; source: string; kind: string; who: string; effect: string; days: number; words: string; why: string; kept: boolean; made_ms: number }
export interface Quiet { on: boolean; night_from: number; night_to: number; friday_from: number; friday_to: number }
export interface DuetView {
  on: boolean; toast?: boolean; sources: Record<string, boolean>; quiet: Quiet; needs: Notice[]; rules: Rule[]; waiting: number;
  status: Record<string, { at: number; what: string }>;
}
export type Reply = { chat?: string; waiting?: string; later?: number; rule?: Rule; open?: string };

const at = Date.UTC(2026, 11, 11, 6, 2);
const n = (id: string, source: string, kind: string, who: string, title: string, detail: string, open: string, extra: Partial<Notice> = {}): Notice =>
  ({ id, source, key: id, kind, who, title, detail, open, urgent: false, made_ms: at, state: "shown", at_ms: at, opened: false, by_rule: "", ...extra });
const sample = (): DuetView => ({
  on: true, toast: true, sources: { gmail: true, excel: true, files: true, attune: true, web: true },
  quiet: { on: true, night_from: 1380, night_to: 420, friday_from: 690, friday_to: 810 },
  needs: [
    n("d1", "gmail", "rfq", "Nile Build", "Nile Build asked for a price", "100 t crawler, 4 days, Sokhna, from 14 Dec", "gmail:1", { urgent: true, by_rule: "r4",
      // DA1: the reply drafted before Ali presses; every number is from the mail (code-checked), the price is left to him
      prepared: { kind: "mail_send", title: "Gmail · send the reply to Nile Build", detail: "To: rfq@nilebuild.example\nSubject: Re: RFQ 100 t crawler\n\nDear Nile Build,\n\nThank you for your request for a 100 t crawler for 4 days at Sokhna from 14 Dec. Our price is [Ali: fill in].\n\nBest regards,\nAli" } }),
    n("d2", "excel", "late_invoice", "Delta Steel Co.", "Delta Steel Co. hasn't paid", "Invoice INV-2026-0212 · 48,450 EGP (42,500 + VAT 5,950) · 9 days late (due 2 Dec)", "Invoices 2026.xlsx · Dec · G4", { days: 9 }),
    n("d3", "files", "paper_ending", "", "Insurance ends in 7 days", "Insurance LTM 1100 until 18-12-2026.pdf · ends 18 Dec 2026", "Papers/Insurance/Insurance LTM 1100 until 18-12-2026.pdf", { days: 7 }),
    n("d4", "attune", "support", "Hana (Attune)", "Hana (Attune) needs your answer", "Can't log in after the update", "support:m1"),
    n("d5", "web", "web_change", "Spare-parts supplier portal", "Spare-parts supplier portal changed", "Spare-parts order #5531 shipped; arrives Sunday 13 Dec.", "https://parts.example.com/orders"),
  ],
  rules: [
    { id: "r1", by: "you", source: "", kind: "", who: "", effect: "mute", days: 0, words: "Don't tell me about newsletters", why: "", kept: true, made_ms: at },
    { id: "r2", by: "you", source: "excel", kind: "late_invoice", who: "", effect: "min_days", days: 7, words: "Late invoices only after 7 days", why: "", kept: true, made_ms: at },
    { id: "r3", by: "learned", source: "web", kind: "web_change", who: "supplier portal", effect: "daily", days: 0, words: "Tell me about website changes from supplier portal once a day", why: "you opened 0 of the last 5", kept: false, made_ms: at },
    { id: "r4", by: "learned", source: "gmail", kind: "rfq", who: "nile build", effect: "urgent", days: 0, words: "Price requests from nile build: urgent", why: "you answered 4 of 4 within an hour", kept: false, made_ms: at },
  ],
  waiting: 0,
  status: {
    excel: { at, what: "checked 6 sheets" }, files: { at, what: "checked 1,240 files" }, attune: { at, what: "checked the support board" },
    gmail: { at, what: "read 9 new mails" }, web: { at, what: "Spare-parts supplier portal: changed" },
  },
});
let pv: DuetView | null = null;
const preview = () => (pv ??= sample());

export async function duetView(): Promise<DuetView> { return inTauri() ? invoke<DuetView>("duet_view") : structuredClone(preview()); }

export async function duetAnswer(id: string, act: "do" | "later" | "stop" | "open"): Promise<Reply> {
  if (inTauri()) return invoke<Reply>("duet_answer", { id, act });
  const v = preview();
  const x = v.needs.find((y) => y.id === id);
  if (!x) throw new Error("not_found");
  if (act === "open") return { open: x.open };
  if (act === "do" && x.prepared) {
    v.needs = v.needs.filter((y) => y.id !== id);
    // the same rule as duet_desk.rs: a part only Ali knows (the price) → the chat, never straight to sending
    if (x.prepared.detail.includes("[Ali: fill in]")) return { chat: `${x.title}: ${x.detail}.\nHere is the reply I drafted. Help me fill in the parts marked [Ali: fill in] (ask me for them), check every number, then show me the final email before anything is sent.\n\n${x.prepared.detail}` };
    return { waiting: "w-" + id };
  }
  v.needs = v.needs.filter((y) => y.id !== id);
  if (act === "later") return { later: Date.now() + 4 * 3600_000 };
  if (act === "stop") {
    const rule: Rule = { id: "r" + (v.rules.length + 1), by: "you", source: x.source, kind: x.kind, who: x.who, effect: "mute", days: 0, words: stopWords(x), why: "", kept: true, made_ms: Date.now() };
    v.rules.push(rule);
    return { rule };
  }
  return { chat: `${x.title}: ${x.detail}. (${sourceName(x.source)}: ${x.open})\n` + doAsk(x.kind) };
}

export async function duetSet(p: { on?: boolean; source?: string; watch?: boolean; quiet?: Quiet }): Promise<DuetView> {
  if (inTauri()) return invoke<DuetView>("duet_set", p);
  const v = preview();
  if (p.on !== undefined) v.on = p.on;
  if (p.source) v.sources[p.source] = !!p.watch;
  if (p.quiet) v.quiet = p.quiet;
  return structuredClone(v);
}

/** DW1: the Windows notification for new messages, on or off. */
export async function duetToast(on: boolean): Promise<DuetView> {
  if (inTauri()) return invoke<DuetView>("duet_toast", { on });
  const v = preview(); v.toast = on; return structuredClone(v);
}

export async function duetRule(id: string, keep: boolean): Promise<DuetView> {
  if (inTauri()) return invoke<DuetView>("duet_rule", { id, keep });
  const v = preview();
  if (keep) v.rules = v.rules.map((r) => (r.id === id ? { ...r, kept: true } : r)); else v.rules = v.rules.filter((r) => r.id !== id);
  return structuredClone(v);
}

/** The same words the laptop writes for "Stop telling me this" (duet.rs `answer`). */
export function stopWords(x: Pick<Notice, "kind" | "who" | "source">): string {
  const k = ({ rfq: "price requests", late_invoice: "late invoices", paper_ending: "papers ending", support: "support messages", web_change: "website changes", payment: "payments" } as Record<string, string>)[x.kind] ?? "messages";
  const who = x.who.trim();
  return who ? `Don't tell me about ${k} from ${who}` : `Don't tell me about ${k} (${sourceName(x.source)})`;
}
export function sourceName(s: string): string {
  return ({ gmail: "Gmail", excel: "Excel folder", files: "Files", attune: "Attune", web: "websites" } as Record<string, string>)[s] ?? "the app";
}
/** The same request the laptop puts in the chat (duet_desk.rs `chat_line`). */
export function doAsk(kind: string): string {
  return ({
    late_invoice: "Write a polite reminder email for this, with the same numbers. Don't send it; show it to me first.",
    paper_ending: "What do I need to do to renew this, and by when? Make me a short checklist.",
    rfq: "Draft the quote from my price list (check every sum) and the reply email. Don't send it; show it to me first.",
    support: "Open this support message and help me answer it.",
  } as Record<string, string>)[kind] ?? "Help me with this. Don't send anything; show it to me first.";
}
