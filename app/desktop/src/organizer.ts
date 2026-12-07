// The Organizer chat (docs/MAIN_SCREEN.md U11, Ali's OK 2026-12-03): carries out an order read by orders.ts
// and writes what it did as lines ("✓ Moved … → Study" + Open). One shared place for the type box, the
// Chat's own box and the Organizer's box. Deleting always asks first; send, pay and install are never done here.
// The lines are kept in this browser (localStorage, in try/catch) so the Organizer remembers what it did.
import { listChats, moveChat, renameChat, trashChat, type ChatRow } from "./chat";
import type { Key } from "./i18n";
import type { Order, Place, Feature } from "./orders";

/** Where an Open button goes. */
export interface Go { place: Place; feature?: Feature; chat?: string }
/** One line. `key` + `p` are turned into words when shown (so a language switch changes them too); `what` is
 *  a key whose words fill {what}. */
export interface Line {
  kind: "done" | "info" | "ask" | "pick" | "fail";
  key: Key; p?: Record<string, string | number>; what?: Key;
  go?: Go; btn?: Key;
  /** ask: the chat to move to the trash once Ali says yes; then the answer. */
  trash?: string; answer?: "yes" | "no";
  /** pick: the chats that fit, and what to do with the one Ali taps. */
  picks?: { id: string; title: string }[]; then?: Order;
  /** info: "Send to Chat" with Ali's words. */
  send?: string;
}
export interface Entry { said: string; at: number; lines: Line[] }

const KEY = "sa_organizer";
const MAX = 40;

export function loadLog(): Entry[] {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return Array.isArray(v) ? v.filter((e) => e && typeof e.said === "string" && Array.isArray(e.lines)).slice(-MAX) : [];
  } catch { return []; }
}
export function saveLog(log: Entry[]): Entry[] {
  const kept = log.slice(-MAX);
  try { localStorage.setItem(KEY, JSON.stringify(kept)); } catch { /* private mode: kept for this visit only */ }
  return kept;
}
export function addEntry(e: Entry): Entry[] { return saveLog([...loadLog(), e]); }
/** Change one line (Ali answered an ask). */
export function setLine(at: number, i: number, line: Line): Entry[] {
  return saveLog(loadLog().map((e) => (e.at === at ? { ...e, lines: e.lines.map((l, j) => (j === i ? line : l)) } : e)));
}

const LABEL: Record<string, Key> = {
  home: "rail.all", chat: "rail.chat", assistants: "rail.assistants", engine: "feat.engine", models: "feat.models",
  skills: "feat.skills", memory: "feat.memory", corrections: "feat.corrections", strength: "feat.strength",
  activity: "feat.activity", settings: "feat.settings",
  adrighem: "proj.adrighem", attune: "proj.attune", study: "proj.study", life: "proj.life", ai: "proj.ai",
};
export const projectLabel = (id: string): Key => LABEL[id] ?? "rail.all";

/** Engine states (engine.ts EngineState) that need Ali to act. */
export const NEEDS_ALI = ["gave_up", "not_installed", "stopped"];

export interface Deps {
  rename: typeof renameChat; move: typeof moveChat; list: typeof listChats;
  /** The engine's state, for "what's waiting". */
  engine: string;
}
export const realDeps = (engine: string): Deps => ({ rename: renameChat, move: moveChat, list: listChats, engine });

/** Carry out an order. Returns the lines, and where to go at once (only for open orders). */
export async function run(o: Order, d: Deps): Promise<{ lines: Line[]; go?: Go }> {
  switch (o.kind) {
    case "go": {
      const g: Go = { place: o.target.place, feature: o.target.feature };
      return { lines: [{ kind: "done", key: "org.opened", what: LABEL[o.target.key], go: g }], go: g };
    }
    case "openChat": {
      const g: Go = { place: "chat", chat: o.id };
      return { lines: [{ kind: "done", key: "org.openedChat", p: { title: o.title }, go: g }], go: g };
    }
    case "rename":
      try {
        const saved = await d.rename(o.id, o.to);
        return { lines: [{ kind: "done", key: "org.renamed", p: { from: o.title, to: saved }, go: { place: "chat", chat: o.id } }] };
      } catch (e) {
        return { lines: [{ kind: "fail", key: String(e).includes("Busy") ? "org.busy" : "org.renameFail", p: { title: o.title } }] };
      }
    case "move":
      try {
        await d.move(o.id, o.project);
        return { lines: [{ kind: "done", key: "org.moved", p: { title: o.title }, what: projectLabel(o.project), go: { place: o.project as Place } }] };
      } catch (e) {
        return { lines: [{ kind: "fail", key: String(e).includes("Busy") ? "org.busy" : "org.moveFail", p: { title: o.title } }] };
      }
    case "trash":
      return { lines: [{ kind: "ask", key: "org.trashAsk", p: { title: o.title }, trash: o.id }] };
    case "which": {
      const all = await d.list("").catch(() => [] as ChatRow[]);
      const picks = o.ids.map((id) => all.find((c) => c.id === id)).filter((c): c is ChatRow => !!c).map((c) => ({ id: c.id, title: c.title }));
      return { lines: [{ kind: "pick", key: "org.which", p: { asked: o.asked, n: picks.length }, picks, then: o.then }] };
    }
    case "noChat":
      return { lines: [{ kind: "fail", key: "org.noChat", p: { asked: o.asked } }] };
    case "waiting": {
      const lines: Line[] = [];
      // only when the engine truly needs Ali (not while it starts or restarts by itself); found by its screenshot
      if (NEEDS_ALI.includes(d.engine)) lines.push({ kind: "info", key: "org.waitEngine", go: { place: "all", feature: "engine" }, btn: "org.show" });
      const recent = (await d.list("").catch(() => [] as ChatRow[])).slice(0, 3);
      if (recent.length) lines.push({ kind: "pick", key: "org.waitRecent", p: { n: recent.length }, picks: recent.map((c) => ({ id: c.id, title: c.title })) });
      if (!lines.length) lines.push({ kind: "info", key: "org.waitNone" });
      lines.push({ kind: "info", key: "org.waitLater" });
      return { lines };
    }
    case "risky": {
      const go: Record<string, Go> = { delete: { place: "chat" }, install: { place: "all", feature: "models" }, send: { place: "chat" }, pay: { place: "all", feature: "settings" } };
      return { lines: [{ kind: "info", key: `org.risky.${o.what}` as Key, go: go[o.what], btn: "org.show" }] };
    }
  }
}

/** The same order again for the chat Ali tapped in a "which one?" list. */
export function withChat(then: Order, c: { id: string; title: string }): Order {
  switch (then.kind) {
    case "rename": return { ...then, id: c.id, title: c.title };
    case "move": return { ...then, id: c.id, title: c.title };
    case "trash": return { kind: "trash", id: c.id, title: c.title };
    default: return { kind: "openChat", id: c.id, title: c.title };
  }
}

/** Moving to the trash after Ali's yes (the file is kept in the trash folder as a backup). */
export async function trashNow(id: string, title: string): Promise<Line> {
  try { await trashChat(id); return { kind: "done", key: "org.trashed", p: { title } }; }
  catch (e) { return { kind: "fail", key: String(e).includes("Busy") ? "org.busy" : "org.trashFail", p: { title } }; }
}
