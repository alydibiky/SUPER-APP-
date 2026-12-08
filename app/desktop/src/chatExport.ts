// TR-U8–U10 (Ali's OK 2026-12-07; W1 + W2 + W3): a WhatsApp or Telegram chat export → one readable record with
// each voice note's text in its place. Talks to src-tauri/src/transcriber_app.rs (chatx_*); the chat is read by
// app/sidecar/transcribe/chat_export.py; the voice notes are written by the Transcriber's own worker.
// Outside the app (browser previews, screenshots) Ali's example from the mock-up plays instead.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";
import type { Line } from "./transcriber";

export type How = "exact" | "close" | "unsure" | "none";
export interface Voice { n: number; path: string | null; how: How | string; apart: number; check: "" | "right" | "wrong" | string; item: string }
export interface Message { n: number; time: string; sender: string | null; text: string; system: boolean; attachment?: { name: string | null; kind: string; omitted: boolean } }
export interface Counts { exact: number; close: number; unsure: number; none: number; wrong: number; sent: number }
export interface ExportView { id: string; name: string; kind: string; added_ms: number; messages: number; people: number; first: string; last: string; counts: Counts }
export interface Export { id: string; name: string; kind: string; source: string; added_ms: number; messages: Message[]; people: string[]; date_guess: boolean; voices: Voice[]; voice_dir: string }
export interface Heard { id: string; state: string; error: string; seconds: number; done_s: number; lines: Line[] }
export interface ChatFull { view: ExportView; export: Export; heard: Record<string, Heard> }

// ---------- pure helpers (tested in tests/chatExport.test.ts) ----------

/** What a voice note's tag says. A Wrong match counts as "no file"; Right makes a time match Ali's own. */
export type Tag = "exact" | "close" | "unsure" | "none" | "right" | "wrong";
export function tagOfVoice(v: Voice): Tag {
  if (!v.path || v.how === "none") return "none";
  if (v.check === "wrong") return "wrong";
  if (v.how === "exact") return "exact";
  if (v.check === "right") return "right";
  return v.how === "close" ? "close" : "unsure";
}

/** Voice notes with a usable file that are not yet sent to the Transcriber (= the "Transcribe N" button). */
export const toSend = (e: Export) => e.voices.filter((v) => v.path && v.how !== "none" && v.check !== "wrong" && !v.item).length;

/** The ✓ line under the title: [i18n key, number] parts, only the ones that are not zero. W1 says "each with its own
 * file" when every voice note is exact. */
export function countParts(v: ExportView, voices: number): [string, number][] {
  const c = v.counts;
  const out: [string, number][] = [["cx.messages", v.messages], ["cx.people", v.people]];
  if (voices === 0) return [...out, ["cx.noVoices", 0]];
  if (c.exact === voices) return [...out, ["cx.allExact", voices]];
  out.push(["cx.voices", voices]);
  if (c.exact) out.push(["cx.ownFile", c.exact]);
  if (c.close) out.push(["cx.byTime", c.close]);
  if (c.unsure) out.push(["cx.unsureN", c.unsure]);
  if (c.none) out.push(["cx.notFound", c.none]);
  return out;
}

/** "2026-12-07T10:02:00" → day "2026-12-07" and time "10:02" (as the chat wrote it; no time-zone change). */
export function dayTime(iso: string): { day: string; time: string } {
  const m = /^(\d{4}-\d{2}-\d{2})[T ](\d{2}:\d{2})/.exec(iso ?? "");
  return m ? { day: m[1], time: m[2] } : { day: "", time: "" };
}
/** "7 Dec 2026" for the day line between messages. */
export function dayText(day: string): string {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(day);
  if (!m) return day;
  const months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
  return `${Number(m[3])} ${months[Number(m[2]) - 1] ?? m[2]} ${m[1]}`;
}

/** Words written with a voice note (the file's own line is not shown); same rule as Rust chat_exports::caption. */
export function caption(kind: string, text: string): string {
  if (kind === "telegram") return (text ?? "").trim();
  return (text ?? "").split("\n").slice(1).join("\n").trim();
}

/** An error code from opening an export → its message key. */
export function cxErr(code: string): "cx.err.no_chat" | "cx.err.broken_zip" | "cx.err.too_big" | "cx.err.other" {
  if (code === "no_chat" || code === "broken_chat" || code === "not_found") return "cx.err.no_chat";
  if (code === "broken_zip") return "cx.err.broken_zip";
  if (code === "too_big" || code === "too_many_files") return "cx.err.too_big";
  return "cx.err.other";
}

/** Dropped on the 🎙 screen: one export file (zip / chat .txt / result.json) is a chat, not a recording. */
export const isChatDrop = (names: string[]) => names.length === 1 && /\.(zip|txt|json)$/i.test(names[0]);

/** A voice note's text from its lines (the Transcriber's own words, not retyped). */
export const heardText = (h: Heard | undefined) => (h?.lines ?? []).map((l) => l.text).join(" ");

// ---------- the Rust desk ----------

export async function chatxList(): Promise<ExportView[]> {
  if (inTauri()) return invoke<ExportView[]>("chatx_list");
  return preview ? [preview.view] : [];
}
export async function chatxGet(id: string): Promise<ChatFull> {
  if (inTauri()) return invoke<ChatFull>("chatx_get", { id });
  if (!preview || preview.view.id !== id) throw "unknown";
  return structuredClone(preview);
}
/** W1: Windows' picker (a file, or with `folder` the export's folder), or what was dropped on the screen. */
export async function chatxOpen(folder: boolean, dropped = false): Promise<ChatFull | null> {
  if (inTauri()) return invoke<ChatFull | null>("chatx_open", { folder, dropped });
  return null;
}
export async function chatxFolder(id: string): Promise<ChatFull | null> {
  if (inTauri()) return invoke<ChatFull | null>("chatx_folder", { id });
  return null;
}
export async function chatxTranscribe(id: string): Promise<ChatFull> {
  if (inTauri()) return invoke<ChatFull>("chatx_transcribe", { id });
  return structuredClone(preview!);
}
export async function chatxCheck(id: string, n: number, check: "" | "right" | "wrong"): Promise<ChatFull> {
  if (inTauri()) return invoke<ChatFull>("chatx_check", { id, n, check });
  const v = preview!.export.voices.find((x) => x.n === n);
  if (v) v.check = check;
  return structuredClone(preview!);
}
export async function chatxSave(id: string, kind: "docx" | "pdf" | "txt"): Promise<string> {
  if (inTauri()) return invoke<string>("chatx_save", { id, kind });
  return `C:\\Users\\Ali\\Documents\\Super App\\Transcripts\\${preview?.view.name ?? "Chat"}.${kind}`;
}
export async function chatxRemove(id: string): Promise<void> {
  if (inTauri()) { await invoke("chatx_remove", { id }); return; }
  preview = null;
}
/** ▶ on a voice note's own file (to check a time match before Right / Wrong). */
export async function chatxSound(id: string, n: number): Promise<Blob | null> {
  if (inTauri()) return new Blob([await invoke<ArrayBuffer>("chatx_sound", { id, n })], { type: "audio/ogg" });
  return null;
}

// ---------- preview (browser only): Ali's example from the mock-up (W2 + W3) ----------

const L = (start: number, end: number, text: string, sure = true, doubt?: number[]): Line => ({ start, end, text, sure, language: "Arabic", speaker: "", doubt });
const MSGS: Message[] = [
  { n: 0, time: "2026-12-07T10:02:00", sender: "Hany", text: "الونش وصل؟", system: false },
  { n: 1, time: "2026-12-07T10:03:00", sender: "Ali", text: "<Media omitted>", system: false, attachment: { name: null, kind: "voice", omitted: true } },
  { n: 2, time: "2026-12-07T10:05:00", sender: "Hany", text: "PTT-20261207-WA0004.opus (file attached)", system: false, attachment: { name: "PTT-20261207-WA0004.opus", kind: "voice", omitted: false } },
  { n: 3, time: "2026-12-07T10:20:00", sender: "Hany", text: "<Media omitted>", system: false, attachment: { name: null, kind: "unknown", omitted: true } },
  { n: 4, time: "2026-12-07T10:31:00", sender: "Ali", text: "<Media omitted>", system: false, attachment: { name: null, kind: "voice", omitted: true } },
  { n: 5, time: "2026-12-08T08:15:00", sender: "Mohamed", text: "The 100 t crane is back at the yard", system: false },
];
let preview: ChatFull | null = {
  view: { id: "cprev", name: "Site team", kind: "whatsapp", added_ms: Date.UTC(2026, 11, 6, 18, 0), messages: 6, people: 3, first: MSGS[0].time, last: MSGS[5].time, counts: { exact: 1, close: 1, unsure: 1, none: 1, wrong: 0, sent: 3 } },
  export: {
    id: "cprev", name: "Site team", kind: "whatsapp", source: "C:\\Users\\Ali\\Downloads\\WhatsApp Chat with Site team.txt", added_ms: Date.UTC(2026, 11, 6, 18, 0),
    messages: MSGS, people: ["Ali", "Hany", "Mohamed"], date_guess: false, voice_dir: "C:\\Users\\Ali\\Phone\\WhatsApp Voice Notes",
    voices: [
      { n: 1, path: "C:\\Users\\Ali\\Phone\\WhatsApp Voice Notes\\PTT-20261207-WA0002.opus", how: "close", apart: 6, check: "", item: "pv1" },
      { n: 2, path: "C:\\Users\\Ali\\Downloads\\PTT-20261207-WA0004.opus", how: "exact", apart: 0, check: "", item: "pv2" },
      { n: 3, path: "C:\\Users\\Ali\\Phone\\WhatsApp Voice Notes\\PTT-20261207-WA0005.opus", how: "unsure", apart: 140, check: "", item: "pv3" },
      { n: 4, path: null, how: "none", apart: 0, check: "", item: "" },
    ],
  },
  heard: {
    "1": { id: "pv1", state: "done", error: "", seconds: 9, done_s: 9, lines: [L(0, 9, "أيوه وصل، ابدأ فرد الرجول بس بعد ما تحط الألواح")] },
    "2": { id: "pv2", state: "done", error: "", seconds: 6, done_s: 6, lines: [L(0, 6, "الألواح في العربية التانية، عشر دقايق وتوصل", true, [2])] },
    "3": { id: "pv3", state: "done", error: "", seconds: 14, done_s: 14, lines: [L(0, 14, "تمام يا باشا، الصور هتوصلك كمان عشر دقايق", false)] },
  },
};
