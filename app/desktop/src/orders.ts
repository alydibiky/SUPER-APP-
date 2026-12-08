// "Order anything from any type box" + the Organizer chat (docs/MAIN_SCREEN.md, Ali's OK U10–U11).
// One shared place reads an order. It is strict on purpose: only a message that is clearly an order
// (a verb + a known place, chat or project, and nothing else) is carried out; anything else is a
// question for the Chat. Ali's words are shown as he typed them; only the matching uses a cleaned copy.
// Delete, send, pay and install are never carried out from here: they always ask first.
import type { ChatRow } from "./chat";

export type Place = "all" | "chat" | "assistants" | "adrighem" | "attune" | "study" | "life" | "ai";
export type Feature = "engine" | "models" | "skills" | "memory" | "corrections" | "strength" | "activity" | "settings";
export interface Target { key: string; place: Place; feature?: Feature }

export type Order =
  | { kind: "go"; target: Target }
  | { kind: "openChat"; id: string; title: string }
  | { kind: "rename"; id: string; title: string; to: string }
  | { kind: "move"; id: string; title: string; project: string }
  | { kind: "trash"; id: string; title: string }
  /** more than one chat fits: Ali taps one, then `then` is carried out for it */
  | { kind: "which"; ids: string[]; asked: string; then: Order }
  | { kind: "noChat"; asked: string }
  | { kind: "waiting" }
  | { kind: "risky"; what: "delete" | "send" | "pay" | "install" };

export const PROJECT_IDS = ["adrighem", "attune", "study", "life", "ai"] as const;

/** Lower-case, one Arabic spelling (أ إ آ → ا, ة → ه, ى → ي), no marks, Western digits, punctuation → space. */
export function clean(s: string): string {
  return s
    .normalize("NFC")
    .toLowerCase()
    .replace(/[​-‏‪-‮⁦-⁩﻿ـ]/g, "")
    .replace(/[ً-ٰٟ]/g, "")
    .replace(/[أإآٱ]/g, "ا")
    .replace(/ة/g, "ه")
    .replace(/ى/g, "ي")
    .replace(/[٠-٩]/g, (d) => String(d.charCodeAt(0) - 0x660))
    .replace(/[۰-۹]/g, (d) => String(d.charCodeAt(0) - 0x6f0))
    .replace(/[^\p{L}\p{N}]+/gu, " ")
    .trim();
}

const T = (key: string, place: Place, feature?: Feature): Target => ({ key, place, feature });
/** Every place an order can open, with the words Ali may use (cleaned spellings). */
const PLACES: [Target, string[]][] = [
  [T("home", "all", "engine"), ["home", "home page", "start", "all", "everything", "الرئيسيه", "الصفحه الرئيسيه", "البدايه", "الكل"]],
  [T("chat", "chat"), ["chat", "chats", "the chat", "الشات", "شات", "المحادثات", "المحادثه", "الدردشه"]],
  [T("assistants", "assistants"), ["assistants", "assistant", "المساعدين", "المساعد", "المساعدات"]],
  [T("engine", "all", "engine"), ["engine", "the engine", "المحرك", "الموتور"]],
  [T("models", "all", "models"), ["models", "model", "the models", "models screen", "الموديلات", "الموديل", "النماذج", "الموديلز"]],
  [T("skills", "all", "skills"), ["skills", "skill", "المهارات", "السكيلز"]],
  [T("memory", "all", "memory"), ["memory", "my memory", "الذاكره", "الميموري"]],
  [T("corrections", "all", "corrections"), ["corrections", "my corrections", "التصحيحات", "التصليحات"]],
  [T("strength", "all", "strength"), ["strength tests", "strength", "tests", "اختبارات القوه", "الاختبارات"]],
  [T("activity", "all", "activity"), ["activity", "what happened", "the log", "log", "history", "السجل", "اللي حصل", "النشاط"]],
  [T("settings", "all", "settings"), ["settings", "options", "preferences", "الاعدادات", "الضبط", "السيتنجز"]],
  [T("adrighem", "adrighem"), ["adrighem", "adrighem project", "ادريجم", "مشروع ادريجم", "الشركه"]],
  [T("attune", "attune"), ["attune", "attune project", "اتيون", "مشروع اتيون"]],
  [T("study", "study"), ["study", "studies", "المذاكره", "الدراسه"]],
  [T("life", "life"), ["life", "my life", "الحياه", "حياتي"]],
  [T("ai", "ai"), ["ai", "ai project", "الذكاء الاصطناعي", "مشروع الذكاء الاصطناعي"]],
];

const OPEN = ["open", "go to", "goto", "take me to", "show", "show me", "switch to", "bring up", "navigate to", "go", "افتح", "افتحلي", "افتح لي", "روح", "روح علي", "روح لي", "وديني", "وديني علي", "وديني ل", "خدني", "خدني علي", "خدني ل", "اعرض", "اعرضلي", "وريني", "ورينى", "اذهب الي", "انتقل الي", "عايز اشوف", "عاوز اشوف"];
const FILL = ["the", "a", "my", "page", "screen", "tab", "please", "pls", "now", "لو سمحت", "من فضلك", "بسرعه", "صفحه", "شاشه", "علي", "الي", "ل", "يا", "دلوقتي"];
const CHAT_WORD = ["chat", "the chat", "conversation", "the conversation", "شات", "الشات", "محادثه", "المحادثه", "الدردشه"];
const WAITING = ["what s waiting", "whats waiting", "what is waiting", "what needs me", "what needs my attention", "anything waiting", "what s pending", "what is pending", "ايه اللي مستني", "ايه اللي مستنيني", "ايه المطلوب مني", "في حاجه مستنياني", "ايه اللي محتاجني", "ما الذي ينتظرني"];
const RISKY: [Order & { kind: "risky" }, string[]][] = [
  [{ kind: "risky", what: "delete" }, ["delete", "remove", "erase", "امسح", "احذف", "شيل"]],
  [{ kind: "risky", what: "send" }, ["send", "email", "ابعت", "ارسل"]],
  [{ kind: "risky", what: "pay" }, ["pay", "ادفع", "اشتري", "buy"]],
  [{ kind: "risky", what: "install" }, ["install", "uninstall", "download", "ثبت", "نزل", "حمل"]],
];

const RISKY_OBJ = ["model", "models", "all", "everything", "chats", "conversations", "memory", "skills", "الموديل", "الموديلات", "موديل", "كل", "الكل", "الشاتات", "المحادثات", "الذاكره", "المهارات"];

/** Fill words at the start or end are dropped ("please open the models now" → "open models"). */
function strip(words: string[]): string[] {
  const fill = new Set(FILL.flatMap((f) => f.split(" ").length === 1 ? [f] : []));
  let w = [...words];
  // multi-word fillers first
  for (const f of FILL.filter((x) => x.includes(" "))) {
    const p = f.split(" ");
    if (w.slice(0, p.length).join(" ") === f) w = w.slice(p.length);
    if (w.slice(-p.length).join(" ") === f) w = w.slice(0, -p.length);
  }
  while (w.length && fill.has(w[0])) w = w.slice(1);
  while (w.length && fill.has(w[w.length - 1])) w = w.slice(0, -1);
  return w;
}

/** The longest phrase of `list` the words start with; returns the rest, or null. */
function after(words: string[], list: string[]): string[] | null {
  let best: string[] | null = null;
  let len = -1;
  for (const p of list) {
    const pw = p.split(" ");
    if (pw.length > len && words.slice(0, pw.length).join(" ") === p) { best = words.slice(pw.length); len = pw.length; }
  }
  return best;
}

function place(words: string[]): Target | null {
  const rest = strip(words).join(" ");
  // "ال" glued on: "الموديلات" and "موديلات" both work
  const forms = [rest, rest.startsWith("ال") ? rest.slice(2) : "ال" + rest];
  for (const [t, names] of PLACES) if (names.some((n) => forms.includes(n))) return t;
  return null;
}

/** Words before a chat's name that are not part of it ("the chat about cranes", "الشات بتاع الونش"). */
const NAME_LEAD = ["about", "on", "named", "called", "titled", "the", "بتاع", "بتاعه", "عن", "اسمه", "اللي", "اللي اسمه", "المسمي"];

/** The ways the asked name may be meant: as written, then without "about", "the", "بتاع"… in front. */
function nameForms(asked: string): string[] {
  let words = clean(asked).split(" ").filter(Boolean);
  const tries = words.length ? [words.join(" ")] : [];
  while (words.length > 1 && NAME_LEAD.includes(words[0])) { words = words.slice(1); tries.push(words.join(" ")); }
  return tries;
}
const exactly = (asked: string, chats: ChatRow[]) => nameForms(asked).map((a) => chats.filter((c) => clean(c.title) === a)).find((e) => e.length) ?? [];

/** The chats whose title holds every word asked for (cleaned); exact title first. */
export function findChats(asked: string, chats: ChatRow[]): ChatRow[] {
  const tries = nameForms(asked);
  if (!tries.length) return [];
  const e = exactly(asked, chats);
  if (e.length) return e;
  const want = tries[tries.length - 1].split(" ");
  return chats.filter((c) => { const t = clean(c.title).split(" "); return want.every((w) => t.includes(w)); });
}

function chatOrder(asked: string, chats: ChatRow[], make: (c: ChatRow) => Order): Order {
  const m = findChats(asked, chats);
  if (m.length === 1) return make(m[0]);
  if (m.length === 0) return { kind: "noChat", asked: unquote(asked) };
  return { kind: "which", ids: m.map((c) => c.id), asked: unquote(asked), then: make({ id: "", title: "", updated_ms: 0, turns: 0 }) };
}

const unquote = (x: string) => x.trim().replace(/^["“'«]+|["”'»]+$/g, "").trim();

const PROJECT_WORDS: Record<string, string[]> = {
  adrighem: ["adrighem", "ادريجم"], attune: ["attune", "اتيون"], study: ["study", "studies", "مذاكره", "دراسه"], life: ["life", "حياه", "حياتي"], ai: ["ai", "الذكاء الاصطناعي", "ذكاء اصطناعي"],
};
export function projectOf(text: string): string | null {
  let w = strip(clean(text).split(" "));
  if (w[0] === "project" || w[0] === "مشروع" || w[0] === "the") w = w.slice(1);
  if (w[w.length - 1] === "project") w = w.slice(0, -1);
  const s = w.join(" ");
  for (const [id, names] of Object.entries(PROJECT_WORDS)) if (names.includes(s) || (s.startsWith("ال") && names.includes(s.slice(2)))) return id;
  return null;
}

/** Ali's text without the marks nobody sees (direction marks, zero-width, tatweel) and a leading "please". */
function plain(text: string): string {
  return text.replace(/[\u200b-\u200f\u202a-\u202e\u2066-\u2069\ufeff\u0640]/g, "").trim()
    .replace(/^(?:please|pls|لو\s+سمحت|من\s+فضلك)[\s,،]+/iu, "").trim();
}

/** Every way to cut "X <join> Y" after the verb; null if the verb isn't there. */
function cuts(text: string, verb: RegExp, join: RegExp, chats: ChatRow[]): [string, string][] | null {
  const v = verb.exec(text);
  if (!v) return null;
  const said = !!v[1]; // "chat" was written
  const rest = text.slice(v[0].length);
  const out: [string, string][] = [];
  for (const m of rest.matchAll(join)) {
    const left = rest.slice(0, m.index).trim();
    const right = rest.slice((m.index ?? 0) + m[0].length).trim();
    if (clean(left) && clean(right) && (said || findChats(left, chats).length)) out.push([left, right]);
  }
  return said || out.length ? out : null;
}

// the chat word is optional; when it is missing, the order counts only if the name is a saved chat
const CHAT_W = "(?:(?:the\\s+)?(chat|conversation)(?=\\s|$))?";
const CHAT_A = "(?:(?:ال)?(شات|محادث[ةه]|دردش[ةه])(?=\\s|$))?";
const RENAME = [new RegExp(`^rename\\s+${CHAT_W}\\s*`, "i"), new RegExp(`^(?:سم[ّ]?[يى]|غي[ّ]?ر\\s+[اأإ]سم)\\s+${CHAT_A}\\s*`, "u")];
const RENAME_JOIN = [/\s+(?:to|as)\s+/gi, /\s+(?:باسم|[اإ]ل[يى]|ل[ـ]?)\s*/gu];
const MOVE = [new RegExp(`^(?:move|put)\\s+${CHAT_W}\\s*`, "i"), new RegExp(`^(?:[اأإآ]نقل|حط[ّ]?)\\s+${CHAT_A}\\s*`, "u")];
const MOVE_JOIN = [/\s+(?:to|into|under|in)\s+/gi, /\s+(?:في|فى|على|علي|[اإ]ل[يى]|ل[ـ]?)\s*/gu];

/** Which "X to Y" cut is meant: the one whose X is a chat's whole title; else the longest X that names a chat; else the first. */
function bestCut(all: [string, string][], chats: ChatRow[], ok: (right: string) => boolean): [string, string] | null {
  const good = all.filter(([, r]) => ok(r));
  const whole = good.find(([l]) => exactly(l, chats).length > 0);
  const named = good.filter(([l]) => findChats(l, chats).length > 0).sort((x, y) => y[0].length - x[0].length);
  return whole ?? named[0] ?? good[0] ?? null;
}

/** Read an order. `chats`: the saved chats (for open / rename / move / delete by name). null = not an order. */
export function understand(text: string, chats: ChatRow[]): Order | null {
  const c = clean(text);
  if (!c || c.length > 200) return null;
  const words = strip(c.split(" "));
  const joined = words.join(" ");
  if (WAITING.some((w) => joined === w)) return { kind: "waiting" };

  const raw = plain(text);
  // rename chat X to Y  ·  سمي الشات X باسم Y  ·  غير اسم الشات X ل Y
  for (let i = 0; i < 2; i++) {
    const all = cuts(raw, RENAME[i], RENAME_JOIN[i], chats);
    if (!all) continue;
    const cut = bestCut(all, chats, () => true);
    if (!cut) return null;
    const to = unquote(cut[1]);
    return chatOrder(cut[0], chats, (r) => ({ kind: "rename", id: r.id, title: r.title, to }));
  }
  // move chat X to (project) P  ·  انقل الشات X لمشروع P  ·  حط الشات X في P
  for (let i = 0; i < 2; i++) {
    const all = cuts(raw, MOVE[i], MOVE_JOIN[i], chats);
    if (!all) continue;
    const cut = bestCut(all, chats, (r) => projectOf(r) !== null);
    if (!cut) return null;
    const project = projectOf(cut[1])!;
    return chatOrder(cut[0], chats, (r) => ({ kind: "move", id: r.id, title: r.title, project }));
  }

  // delete chat X → asks first (it goes to the trash, a backup)
  const del = after(words, ["delete", "remove", "trash", "امسح", "احذف", "شيل"]);
  if (del) {
    const rest = after(strip(del), CHAT_WORD);
    if (rest && rest.length) return chatOrder(rest.join(" "), chats, (r) => ({ kind: "trash", id: r.id, title: r.title }));
  }

  // open chat X / open a place
  const op = after(words, OPEN);
  if (op) {
    const rest = strip(op);
    const chatRest = after(rest, CHAT_WORD);
    if (chatRest && chatRest.length) return chatOrder(chatRest.join(" "), chats, (r) => ({ kind: "openChat", id: r.id, title: r.title }));
    const t = place(rest);
    return t ? { kind: "go", target: t } : null;
  }

  // "delete my models", "install a model", "send everything": never done from here, it always asks first.
  // Only when the object is something in the app; "remove duplicates from 3, 3, 5" is a question for the Chat.
  for (const [o, verbs] of RISKY) {
    const r = after(words, verbs);
    if (r) { const rest = strip(r); if (rest.length && (place(rest) || RISKY_OBJ.includes(rest[0]))) return o; }
  }
  return null;
}
