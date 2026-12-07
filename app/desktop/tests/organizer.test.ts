// The Organizer carries out what orders.ts read, and writes it as lines. Here with a pretend chat store.
import { describe, expect, it } from "vitest";
import type { ChatRow } from "../src/chat";
import { t } from "../src/i18n";
import { understand } from "../src/orders";
import { loadLog, run, withChat, type Deps, type Line } from "../src/organizer";

function store(busy = false) {
  const rows: ChatRow[] = [
    { id: "a", title: "Turkish practice", updated_ms: 3, turns: 2, project: "" },
    { id: "b", title: "Turkish grammar", updated_ms: 2, turns: 2, project: "" },
    { id: "c", title: "Crane 25t load chart", updated_ms: 1, turns: 2, project: "" },
  ];
  const d: Deps = {
    engine: "ready",
    list: async () => rows.map((r) => ({ ...r })),
    rename: async (id, title) => { if (busy) throw "Busy"; const r = rows.find((x) => x.id === id)!; r.title = title.trim(); return r.title; },
    move: async (id, project) => { if (busy) throw "Busy"; rows.find((x) => x.id === id)!.project = project; },
  };
  return { rows, d };
}
const say = (l: Line) => t("en", l.key, { ...(l.p ?? {}), ...(l.what ? { what: t("en", l.what) } : {}) });
const order = async (text: string, s = store()) => ({ s, r: await run(understand(text, await s.d.list(""))!, s.d) });

describe("organizer", () => {
  it("renames, moves and opens, each with a line and an Open place", async () => {
    let { s, r } = await order("rename chat crane to Load chart LTM");
    expect(s.rows[2].title).toBe("Load chart LTM");
    expect(say(r.lines[0])).toBe('Renamed "Crane 25t load chart" → "Load chart LTM".');
    expect(r.lines[0].go).toEqual({ place: "chat", chat: "c" });
    ({ s, r } = await order("انقل الشات LTM لمشروع ادريجم", s));
    expect(s.rows[2].project).toBe("adrighem");
    expect(say(r.lines[0])).toBe('Moved "Load chart LTM" → Adrighem.');
    expect(r.go).toBeUndefined(); // moving doesn't jump away; the line has the Open button
    ({ r } = await order("افتح الموديلات"));
    expect(r.go).toEqual({ place: "all", feature: "models" });
  });

  it("asks before the trash, never deletes by itself", async () => {
    const { r } = await order("delete chat crane");
    expect(r.lines[0]).toMatchObject({ kind: "ask", trash: "c" });
    expect(r.go).toBeUndefined();
  });

  it("two chats fit: Ali picks one, then the same order runs for it", async () => {
    const s = store();
    const { r } = await order("move chat turkish to study", s);
    const l = r.lines[0];
    expect(l.kind).toBe("pick");
    expect(l.picks!.map((p) => p.id)).toEqual(["a", "b"]);
    await run(withChat(l.then!, l.picks![1]), s.d);
    expect(s.rows.map((x) => x.project)).toEqual(["", "study", ""]);
  });

  it("a busy chat says so; risky and waiting lines", async () => {
    expect((await order("rename chat crane to X", store(true))).r.lines[0].key).toBe("org.busy");
    expect((await order("install a model")).r.lines[0]).toMatchObject({ key: "org.risky.install", go: { feature: "models" } });
    const w = await order("what's waiting?");
    expect(w.r.lines.map((l) => l.key)).toEqual(["org.waitRecent", "org.waitLater"]);
    expect(w.r.lines[0].picks!.length).toBe(3);
    // the engine's real state names (it says "ready", never "running"); only these need Ali
    for (const [state, needs] of [["ready", false], ["starting", false], ["restarting", false], ["gave_up", true], ["not_installed", true], ["stopped", true]] as const) {
      const s = store(); s.d.engine = state;
      expect((await order("what's waiting", s)).r.lines[0].key === "org.waitEngine", state).toBe(needs);
    }
  });

  it("a broken saved log is ignored, not a crash", () => {
    const g = globalThis as unknown as { localStorage?: unknown };
    const old = g.localStorage;
    g.localStorage = { getItem: () => "{not json", setItem: () => { throw new Error("full"); } };
    expect(loadLog()).toEqual([]);
    g.localStorage = { getItem: () => JSON.stringify([{ said: 1 }, { said: "ok", at: 1, lines: [] }]), setItem: () => {} };
    expect(loadLog().map((e) => e.said)).toEqual(["ok"]);
    g.localStorage = old;
  });
});
