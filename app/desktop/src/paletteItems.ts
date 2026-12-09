// The command bar (Ctrl K, approved mock-up workspace_k2_combined.html ".pal"): one list of everything Ali can
// open (screens, projects, saved chats), filtered as he types in any Arabic spelling. Enter carries out an
// order if it is one (orders.ts), else opens the first match, else sends the words to the Chat.
import type { ChatRow } from "./chat";
import type { Key } from "./i18n";
import { clean, type Feature, type Place } from "./orders";
import type { Go } from "./organizer";

export interface Item { id: string; label: Key | null; title: string; group: "screen" | "project" | "chat"; go: Go; words: string }

/** Extra words a screen is also found by (Arabic and Egyptian too). */
const SCREENS: [string, Key, Place, Feature | undefined, string][] = [
  ["home", "rail.all", "all", "engine", "home all everything الرئيسيه الكل كل حاجه"],
  ["chat", "rail.chat", "chat", undefined, "chat chats الشات المحادثات"],
  ["assistants", "rail.assistants", "assistants", undefined, "assistants المساعدين"],
  ["engine", "feat.engine", "all", "engine", "engine المحرك"],
  ["models", "feat.models", "all", "models", "models الموديلات النماذج"],
  ["skills", "feat.skills", "all", "skills", "skills المهارات"],
  ["memory", "feat.memory", "all", "memory", "memory الذاكره"],
  ["corrections", "feat.corrections", "all", "corrections", "corrections التصحيحات"],
  ["strength", "feat.strength", "all", "strength", "strength tests اختبارات القوه"],
  ["activity", "feat.activity", "all", "activity", "activity what happened log السجل اللي حصل"],
  ["settings", "feat.settings", "all", "settings", "settings الاعدادات"],
];
const PROJECTS: [Place, Key, string][] = [
  ["adrighem", "proj.adrighem", "adrighem ادريجم الشركه"], ["attune", "proj.attune", "attune اتيون"],
  ["study", "proj.study", "study المذاكره الدراسه"], ["life", "proj.life", "life الحياه"], ["ai", "proj.ai", "ai الذكاء الاصطناعي"],
];

/** Everything, in the order shown when nothing is typed: screens, projects, then chats (newest first). */
export function items(chats: ChatRow[], label: (k: Key) => string): Item[] {
  return [
    ...SCREENS.map(([id, k, place, feature, w]) => ({ id: "s:" + id, label: k, title: label(k), group: "screen" as const, go: { place, feature }, words: clean(label(k) + " " + w) })),
    ...PROJECTS.map(([place, k, w]) => ({ id: "p:" + place, label: k, title: label(k), group: "project" as const, go: { place }, words: clean(label(k) + " " + w) })),
    ...chats.map((c) => ({ id: "c:" + c.id, label: null, title: c.title, group: "chat" as const, go: { place: "chat" as Place, chat: c.id }, words: clean(c.title) })),
  ];
}

/** Items holding every typed word (a word may be the start of one: "mod" finds Models, "الم" finds المذاكرة);
 *  "ال" in front is optional on both sides. */
export function filter(q: string, all: Item[]): Item[] {
  const forms = (w: string) => (/^ال./.test(w) ? [w, w.slice(2)] : [w]);
  const want = clean(q).split(" ").filter(Boolean);
  if (!want.length) return all;
  return all.filter((it) => {
    const have = it.words.split(" ").flatMap(forms);
    return want.every((w) => forms(w).some((f) => have.some((h) => h.startsWith(f))));
  });
}
