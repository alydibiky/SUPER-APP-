// The phone app's screens (Ali's U5, U6, U7, OK 2026-12-08), shown by the same React app in phone mode
// (index.html?phone). The logic here is pure and tested (tests/phoneMode.test.ts); the phone app's own shell
// (Tauri on Android, app/mobile-probe) will give the real link. Until that shell exists, the phone side runs on a
// clearly labelled example: Ali's saved chats and libraries, and three voice notes.
//
// U7: questions, voice notes and photos wait on the phone with no signal. Each goes waiting → sent → done (or
// failed → waiting again on Retry), never backwards, and the phone tells Ali once when transcripts and answers are back.

export type Kind = "ask" | "voice" | "photo";
export type QState = "waiting" | "sent" | "done" | "failed";
export interface QItem { id: string; kind: Kind; title: string; added_ms: number; state: QState; seconds?: number; mb?: number; result?: string; why?: string }
export interface Queue { items: QItem[]; told: string[] }

export type QEvent =
  | { e: "add"; item: Omit<QItem, "state"> }
  | { e: "delivered"; id: string }
  | { e: "done"; id: string; result: string }
  | { e: "failed"; id: string; why: string }
  | { e: "retry"; id: string };

/** One event → the new queue. Unknown ids, repeats and steps backwards change nothing. */
export function step(q: Queue, ev: QEvent): Queue {
  if (ev.e === "add") {
    if (q.items.some((i) => i.id === ev.item.id)) return q; // the same thing added twice is kept once
    return { ...q, items: [...q.items, { ...ev.item, state: "waiting" }] };
  }
  const i = q.items.findIndex((x) => x.id === ev.id);
  if (i < 0) return q;
  const it = q.items[i];
  let next: QItem | null = null;
  if (ev.e === "delivered" && it.state === "waiting") next = { ...it, state: "sent" };
  // done may arrive before "delivered" (the line dropped after the laptop got it): still done, once
  if (ev.e === "done" && (it.state === "waiting" || it.state === "sent")) next = { ...it, state: "done", result: ev.result };
  if (ev.e === "failed" && (it.state === "waiting" || it.state === "sent")) next = { ...it, state: "failed", why: ev.why };
  if (ev.e === "retry" && it.state === "failed") next = { ...it, state: "waiting", why: undefined };
  if (!next) return q;
  const items = q.items.slice();
  items[i] = next;
  return { ...q, items };
}

/** What goes out next when the laptop can be reached: everything waiting, oldest first. */
export function toSend(q: Queue, online: boolean): QItem[] {
  return online ? q.items.filter((i) => i.state === "waiting").sort((a, b) => a.added_ms - b.added_ms) : [];
}

/** The 🔔 notice for things that came back since the last notice; each item is told once. */
export function notice(q: Queue): { q: Queue; voices: number; answers: number; photos: number } {
  const fresh = q.items.filter((i) => i.state === "done" && !q.told.includes(i.id));
  const n = (k: Kind) => fresh.filter((i) => i.kind === k).length;
  return { q: fresh.length ? { ...q, told: [...q.told, ...fresh.map((i) => i.id)] } : q, voices: n("voice"), answers: n("ask"), photos: n("photo") };
}

/** 245 → "4:05". */
export const mmss = (s: number) => `${Math.floor(Math.max(0, s) / 60)}:${String(Math.round(Math.max(0, s)) % 60).padStart(2, "0")}`;

/** What is still waiting or on its way: counts, voice time and photo size (worked out from the items). */
export function waitingTotals(q: Queue) {
  const open = q.items.filter((i) => i.state === "waiting" || i.state === "sent" || i.state === "failed");
  const voices = open.filter((i) => i.kind === "voice"), photos = open.filter((i) => i.kind === "photo");
  const seconds = voices.reduce((s, v) => s + (v.seconds ?? 0), 0);
  const mb = Math.round(photos.reduce((s, p) => s + (p.mb ?? 0), 0) * 10) / 10;
  return { items: open.length, asks: open.filter((i) => i.kind === "ask").length, voices: voices.length, seconds, photos: photos.length, mb };
}

const KEY = "sa_phone_queue";
export function loadQueue(): Queue {
  try {
    const q = JSON.parse(localStorage.getItem(KEY) ?? "null");
    if (q && Array.isArray(q.items) && Array.isArray(q.told)) return q as Queue;
  } catch { /* broken or no storage: start empty */ }
  return { items: [], told: [] };
}
export function saveQueue(q: Queue): void { try { localStorage.setItem(KEY, JSON.stringify(q)); } catch { /* storage off: kept for this visit */ } }

// ---------- the saved copy (U5): what the laptop's `sync` sends ----------

export interface SavedTurn { who: "user" | "app" | string; text: string }
export interface SavedChat { id: string; title: string; updated_ms: number; turns: SavedTurn[] }
export interface Passage { book: string; page: string; text: string; words: string[] }
export interface SavedLib { name: string; passages: Passage[] }
export interface Saved { updated_ms: number; chats: SavedChat[]; libs: SavedLib[] }
export interface Hit { lib: string; book: string; page: string; text: string; score: number }

/** "updated 17:20" (today) or "updated 7 Dec, 17:20". */
export function updatedText(ms: number, now = Date.now()): string {
  const d = new Date(ms), n = new Date(now);
  const time = d.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" });
  return d.toDateString() === n.toDateString() ? time : `${d.toLocaleDateString("en-GB", { day: "numeric", month: "short" })}, ${time}`;
}

// ---------- the example (until the phone shell exists) ----------

const T0 = Date.UTC(2026, 11, 8, 15, 20); // 17:20 on a phone set to Cairo time (screenshots use Africa/Cairo)
export const EXAMPLE_SAVED: Saved = {
  updated_ms: T0,
  chats: [
    { id: "c1", title: "Quote Al-Sayer", updated_ms: T0 - 3_600_000, turns: [
      { who: "user", text: "Total for 2 days of the 100 t crane at 1,250 KWD a day + 180 KWD transport?" },
      { who: "app", text: "2 × 1,250 + 180 = 2,680.000 KWD." }] },
    { id: "c2", title: "Crane lift Ahmadi", updated_ms: T0 - 7_200_000, turns: [
      { who: "user", text: "الحمولة 12.5 طن والهوك بلوك 0.9 والسلينجات 0.6، على 18 متر الجدول 17.5 طن. نسبة كام؟" },
      { who: "app", text: "الإجمالي 14 طن. 14 ÷ 17.5 = 80٪ من الجدول." }] },
  ],
  libs: [{ name: "Crane manuals", passages: [
    { book: "LTM 1100 operator manual", page: "187", text: "At 12 m radius with 18.6 t counterweight the load chart allows 18.6 t on the main hook.", words: [] },
    { book: "Rigging handbook", page: "42", text: "Check the winch brake before every lift: lift the load 10 cm and hold it for 1 minute.", words: [] },
  ] }],
};

/** Example search only (the phone shell searches with app/phonelink offline::search, the laptop's own rules). */
export function exampleSearch(saved: Saved, q: string): Hit[] {
  const ws = q.toLowerCase().split(/\s+/).filter((w) => w.length > 2);
  if (!ws.length) return [];
  return saved.libs.flatMap((l) => l.passages.map((p) => ({ lib: l.name, book: p.book, page: p.page, text: p.text,
    score: Math.round(100 * ws.filter((w) => p.text.toLowerCase().includes(w)).length / ws.length) })))
    .filter((h) => h.score > 0).sort((a, b) => b.score - a.score);
}

export const EXAMPLE_QUEUE: Queue = {
  told: [],
  items: [
    { id: "a1", kind: "ask", title: "Load at 12 m?", added_ms: T0 - 900_000, state: "waiting" },
    { id: "v1", kind: "voice", title: "Voice note · GC-15 ground check", added_ms: T0 - 800_000, state: "waiting", seconds: 72 },
    { id: "v2", kind: "voice", title: "Voice note · Al-Sayer call back", added_ms: T0 - 700_000, state: "waiting", seconds: 48 },
    { id: "v3", kind: "voice", title: "Voice note · rigging plan", added_ms: T0 - 600_000, state: "waiting", seconds: 125 },
  ],
};
