// Learn ↔ the laptop (src-tauri/src/learn_desk.rs → sidecar/learn/learn_app.py, which decides everything exact:
// lesson checks, grading, FSRS dates, the streak). Outside the app (preview, screenshots) a small stand-in plays the
// first lesson and three cards, so the screen can be seen and tested.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export type Rating = "again" | "hard" | "good" | "easy";
export interface Counts { new: number; review: number; total: number }
export interface CardView { id: number; front: string; back: string; source: string; due: string; created: string; tags: string[]; example: string; new: boolean }
export interface NextCard extends CardView { after: Record<Rating, number> }
export interface LessonRow { id: string; unit: string; n: number; title: string; done: string | null }
export interface Word { front: string; back: string; ar?: string; example: string; example_back?: string }
export type Exercise =
  | { type: "pick"; q: string; options: string[]; answer: string }
  | { type: "order"; q: string; tokens: string[]; answer: string }
  | { type: "type"; q: string; answer: string; accept?: string[] }
  | { type: "match"; pairs: [string, string][] };
export interface Lesson { id: string; lang?: string; unit: string; title: string; words: Word[]; exercises: Exercise[] }
export interface View { counts: Counts; streak: number; lessons: LessonRow[]; cards: CardView[]; decks: string[] }
export type Grade = "right" | "almost" | "wrong";
export interface Msg { role: "system" | "user" | "assistant"; content: string }

const now = () => new Date().toISOString();
async function call<T>(req: Record<string, unknown>): Promise<T> {
  if (inTauri()) return invoke<T>("learn", { req: { now: now(), ...req } });
  return preview(req) as T;
}
export const learnView = (deck: string, q = "") => call<View>({ cmd: "view", deck, q });
export const learnNext = (deck: string) => call<NextCard | null>({ cmd: "next", deck });
export const learnAnswer = (deck: string, id: number, rating: Rating) => call<{ counts: Counts; streak: number }>({ cmd: "answer", deck, id, rating });
export const learnUndo = () => call<{ id: number | null }>({ cmd: "undo" });
export const learnLesson = (id: string) => call<Lesson | null>({ cmd: "lesson", id });
export const learnFinish = (deck: string, id: string) => call<{ done: boolean; added: number }>({ cmd: "finish", deck, id });
export const learnGrade = (exercise: Exercise, given: unknown) => call<{ grade: Grade }>({ cmd: "grade", exercise, given });
export const learnAdd = (deck: string, card: { front: string; back: string; example?: string; tags?: string[] }, source = "") =>
  call<{ added: boolean; id?: number; problems: string[] }>({ cmd: "add", deck, card, source });
export const learnCheck = (lesson: unknown) => call<{ problems: string[] }>({ cmd: "lesson_check", lesson });
export const learnSaveLesson = (deck: string, lesson: unknown) => call<{ saved: boolean; problems: string[] }>({ cmd: "save_lesson", deck, lesson });
export const learnMorning = (deck = "Turkish") => call<Counts & { deck: string; streak: number }>({ cmd: "morning", deck });
export async function learnAsk(msgs: Msg[]): Promise<string> {
  if (inTauri()) return invoke<string>("learn_ask", { msgs });
  await new Promise((r) => setTimeout(r, 200));
  return msgs.some((m) => m.content.includes("(CARD)")) ? '{"front":"çay","back":"tea","ar":"شاي","example":"Bir çay, lütfen.","tags":["drinks"]}' : JSON.stringify(PV_LESSON);
}
/** A photo of a sign → its text (the OCR pack reads it on the laptop; nothing is sent anywhere). */
export async function learnReadPhoto(file: Blob): Promise<string> {
  const b64 = await new Promise<string>((ok, bad) => { const r = new FileReader(); r.onload = () => ok(String(r.result).split(",")[1] ?? ""); r.onerror = () => bad(r.error); r.readAsDataURL(file); });
  if (inTauri()) return invoke<string>("learn_read_photo", { b64 });
  return "DİKKAT VİNÇ ÇALIŞIYOR";
}

/** "1 min", "5½ min", "10 min", "8 days" (what each button would do). */
export function wait(sec: number): string {
  if (sec < 3600) { const m = sec / 60; return (Number.isInteger(m) ? String(m) : Math.floor(m) + (m % 1 === 0.5 ? "½" : "")) + " min"; }
  if (sec < 86400) { const h = Math.round(sec / 3600); return h + (h === 1 ? " hour" : " hours"); }
  const d = Math.round(sec / 86400); return d + (d === 1 ? " day" : " days");
}

/** The first whole JSON object in a model's answer (words or a code fence around it are fine); null if none. */
export function firstJson(answer: string): unknown {
  const s = answer.indexOf("{"); if (s < 0) return null;
  let depth = 0, str = false, esc = false;
  for (let i = s; i < answer.length; i++) {
    const c = answer[i];
    if (str) { if (esc) esc = false; else if (c === "\\") esc = true; else if (c === '"') str = false; continue; }
    if (c === '"') str = true; else if (c === "{") depth++;
    else if (c === "}" && --depth === 0) { try { return JSON.parse(answer.slice(s, i + 1)); } catch { return null; } }
  }
  return null;
}

/** What the model is told to write a lesson (LN-U2); the helper checks the answer and the problems go back. */
export function lessonMessages(deck: string, unit: string, known: string[], last?: { answer: string; problems: string[] }): Msg[] {
  const sys = `You write short ${deck} lessons for an Egyptian engineer (English and Egyptian Arabic speaker), like a language app.
Answer with ONE JSON object only:
{"id":"<unique-id>","unit":"${unit}","title":"<short title>","words":[5 × {"front":"<${deck} word or phrase>","back":"<English>","ar":"<Egyptian Arabic>","example":"<short ${deck} sentence using it>","example_back":"<English>"}],
 "exercises":[4-8 × one of
  {"type":"pick","q":"<a word from the lesson, or its English>","options":[2-4 choices, all different],"answer":"<the one right choice>"},
  {"type":"order","q":"<English sentence>","tokens":[the ${deck} sentence's words, shuffled],"answer":"<the ${deck} sentence>"},
  {"type":"type","q":"<English>","answer":"<${deck}>"},
  {"type":"match","pairs":[[${deck}, English] × 2-5]}]}
Exactly one choice may be right. Use only new words, not these: ${known.slice(0, 200).join(", ") || "(none yet)"}.`;
  const m: Msg[] = [{ role: "system", content: sys }, { role: "user", content: `Write the next lesson of the unit "${unit}".` }];
  if (last) { m.push({ role: "assistant", content: last.answer }); m.push({ role: "user", content: `That lesson has problems: ${last.problems.join("; ")}. Fix them and answer with the whole JSON again.` }); }
  return m;
}
/** What the model is told to make one card from anything Ali saved (LN-U4). */
export function cardMessages(deck: string, text: string): Msg[] {
  return [
    { role: "system", content: `Make ONE ${deck} flashcard from what the person saved (a word, a sentence, or text read from a photo of a sign). Answer with ONE JSON object only (CARD):
{"front":"<${deck}>","back":"<English>","ar":"<Egyptian Arabic>","example":"<short ${deck} sentence>","tags":[1-3 short topic words]}` },
    { role: "user", content: text.trim() },
  ];
}

// ---- preview only (no laptop): the first lesson, three cards, answers kept in memory -----------------------------
const PV_LESSON: Lesson = {
  id: "tr-greetings-1", lang: "tr", unit: "Greetings", title: "Hello and goodbye",
  words: [
    { front: "merhaba", back: "hello", ar: "أهلاً", example: "Merhaba, nasılsın?", example_back: "Hello, how are you?" },
    { front: "günaydın", back: "good morning", ar: "صباح الخير", example: "Günaydın, Ahmet Bey!", example_back: "Good morning, Mr Ahmet!" },
    { front: "iyi akşamlar", back: "good evening", ar: "مساء الخير", example: "İyi akşamlar, hoş geldiniz.", example_back: "Good evening, welcome." },
    { front: "hoşça kal", back: "goodbye", ar: "مع السلامة", example: "Hoşça kal, yarın görüşürüz.", example_back: "Goodbye, see you tomorrow." },
    { front: "teşekkür ederim", back: "thank you", ar: "شكراً", example: "Yardımın için teşekkür ederim.", example_back: "Thank you for your help." },
  ],
  exercises: [
    { type: "pick", q: "merhaba", options: ["hello", "goodbye", "thank you", "good evening"], answer: "hello" },
    { type: "order", q: "Hello, how are you?", tokens: ["nasılsın?", "Merhaba,"], answer: "Merhaba, nasılsın?" },
    { type: "type", q: "thank you", answer: "teşekkür ederim" },
    { type: "match", pairs: [["merhaba", "hello"], ["hoşça kal", "goodbye"], ["günaydın", "good morning"]] },
  ],
};
const pv = {
  lessons: [
    { id: "tr-greetings-1", unit: "Greetings", n: 1, title: "Hello and goodbye", done: null },
    { id: "tr-greetings-2", unit: "Greetings", n: 2, title: "How are you?", done: null },
    { id: "tr-numbers-1", unit: "Numbers", n: 1, title: "One to five", done: null },
    { id: "tr-site-1", unit: "At the site", n: 1, title: "Cranes and loads", done: null },
  ] as LessonRow[],
  cards: [
    { id: 3, front: "vinç", back: "crane · ونش", source: "Lesson: Cranes and loads", due: "", created: "", tags: ["At the site"], example: "Vinç hazır mı?", new: true },
    { id: 2, front: "yük", back: "load · حمولة", source: "Lesson: Cranes and loads", due: "", created: "", tags: ["At the site"], example: "Yük kaç ton?", new: true },
    { id: 1, front: "merhaba", back: "hello · أهلاً", source: "Lesson: Hello and goodbye", due: "", created: "", tags: ["Greetings"], example: "Merhaba, nasılsın?", new: false },
  ] as CardView[],
  answered: [] as number[], streak: 4,
};
const norm = (s: string) => s.replace(/[‎‏‪-‮⁦-⁩]/g, "").replace(/İ/g, "i").toLocaleLowerCase("en").split(/\s+/).filter(Boolean).join(" ").replace(/[.,!?;:]+$/, "");
const plainTr = (s: string) => norm(s).replace(/[şğçöüıâîû]/g, (c) => ({ ş: "s", ğ: "g", ç: "c", ö: "o", ü: "u", ı: "i", â: "a", î: "i", û: "u" }[c] ?? c));
function preview(req: Record<string, unknown>): unknown {
  const due = pv.cards.filter((c) => !pv.answered.includes(c.id));
  const counts = { new: due.filter((c) => c.new).length, review: due.filter((c) => !c.new).length, total: due.length };
  switch (req.cmd) {
    case "view": { const q = norm(String(req.q ?? "")); return { counts, streak: pv.streak, lessons: pv.lessons, decks: ["Turkish"], cards: pv.cards.filter((c) => !q || plainTr([c.front, c.back, c.example, ...c.tags].join(" ")).includes(plainTr(q))) }; }
    case "next": return due[0] ? { ...due[0], after: due[0].new ? { again: 60, hard: 330, good: 600, easy: 691200 } : { again: 600, hard: 86400 * 2, good: 86400 * 4, easy: 86400 * 11 } } : null;
    case "answer": pv.answered.push(Number(req.id)); return { counts: { ...counts, total: counts.total - 1 }, streak: pv.streak };
    case "undo": return { id: pv.answered.pop() ?? null };
    case "lesson": return req.id === PV_LESSON.id ? PV_LESSON : { ...PV_LESSON, id: String(req.id) };
    case "finish": { const l = pv.lessons.find((x) => x.id === req.id); if (l) l.done = now(); return { done: true, added: 5 }; }
    case "grade": {
      const e = req.exercise as Exercise, g = req.given;
      if (e.type === "match") { const want = new Set(e.pairs.map(([a, b]) => norm(a) + "␟" + norm(b))); const got = Array.isArray(g) ? (g as [string, string][]).map(([a, b]) => norm(a) + "␟" + norm(b)) : []; return { grade: got.length === want.size && got.every((x) => want.has(x)) ? "right" : "wrong" }; }
      const s = String(g ?? ""); const ans = [e.answer, ...(e.type === "type" ? e.accept ?? [] : [])];
      if (ans.some((a) => norm(a) === norm(s))) return { grade: "right" };
      if ((e.type === "type" || e.type === "order") && ans.some((a) => plainTr(a) === plainTr(s))) return { grade: "almost" };
      return { grade: "wrong" };
    }
    case "add": { const c = req.card as CardView; if (pv.cards.some((x) => norm(x.front) === norm(c.front))) return { added: false, problems: ["already_in_your_cards"] }; pv.cards.unshift({ ...c, id: pv.cards.length + 1, source: String(req.source ?? ""), due: "", created: "", tags: c.tags ?? [], example: c.example ?? "", new: true }); return { added: true, id: pv.cards.length, problems: [] }; }
    case "lesson_check": return { problems: [] };
    case "save_lesson": { const l = req.lesson as Lesson; pv.lessons.push({ id: l.id, unit: l.unit, n: 9, title: l.title, done: null }); return { saved: true, problems: [] }; }
    case "morning": return { deck: "Turkish", ...counts, streak: pv.streak };
    default: return null;
  }
}
