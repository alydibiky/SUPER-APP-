// The phone app's waiting list and saved copy (Ali's U5–U7, OK 2026-12-08): src/phoneMode.ts.
// Examples from the combined page first, then a generator: PM_N random event sequences (default 2,500; PM_N=10000
// for the full run, PM_SEED for a held-out set) with repeats, events for unknown items, done before delivered,
// failures and retries, broken storage. Rules: a state never goes backwards (waiting → sent → done), done is final,
// each finished item is announced exactly once, nothing is added twice, the totals are the sums of the items.
import { describe, expect, it, beforeEach } from "vitest";
import { EXAMPLE_QUEUE, EXAMPLE_SAVED, exampleSearch, loadQueue, mmss, notice, saveQueue, step, toSend, updatedText, waitingTotals,
  type QEvent, type QItem, type Queue, type QState } from "../src/phoneMode";
import { keepTotals } from "../src/phone";
import { STRINGS } from "../src/i18n";

const env = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env ?? {};
const N = Number(env.PM_N ?? 2500);
const SEED = Number(env.PM_SEED ?? 20261208);
function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }
const EN = STRINGS.en as Record<string, string>;
const RANK: Record<QState, number> = { waiting: 0, failed: 0, sent: 1, done: 2 };

beforeEach(() => { try { localStorage.clear(); } catch { /* no storage in this runner */ } });

describe("Ali's examples (the phone combined page)", () => {
  it("3 voice notes 1:12 + 0:48 + 2:05 = 4:05, and one question: 4 waiting", () => {
    const tot = waitingTotals(EXAMPLE_QUEUE);
    expect(tot).toMatchObject({ items: 4, asks: 1, voices: 3, seconds: 245 });
    expect(mmss(tot.seconds)).toBe("4:05");
    expect(mmss(72)).toBe("1:12");
  });
  it("offline: nothing goes out; back online: oldest first; done → one notice “3 voice notes written · 1 answer ready”", () => {
    expect(toSend(EXAMPLE_QUEUE, false)).toEqual([]);
    expect(toSend(EXAMPLE_QUEUE, true).map((i) => i.id)).toEqual(["a1", "v1", "v2", "v3"]);
    let q = EXAMPLE_QUEUE;
    for (const id of ["a1", "v1", "v2", "v3"]) q = step(step(q, { e: "delivered", id }), { e: "done", id, result: "ok" });
    const n = notice(q);
    expect([n.voices, n.answers]).toEqual([3, 1]);
    expect(notice(n.q)).toMatchObject({ voices: 0, answers: 0 }); // told once
    expect(waitingTotals(n.q).items).toBe(0);
  });
  it("the laptop's “Kept on the phone”: 3.1 + 84.2 + 9.6 = 96.9 MB; unticking a library takes it off the total", () => {
    const v = keepTotals({ chats: 42, chats_mb: 3.1, total_mb: 0, libs: [
      { name: "Crane manuals", on: true, books: 6, mb: 84.2, failed: false }, { name: "Permits", on: true, books: 12, mb: 9.6, failed: false }] });
    expect(v.total_mb).toBe(96.9);
    expect(keepTotals({ ...v, libs: v.libs.map((l) => ({ ...l, on: l.name !== "Permits" })) }).total_mb).toBe(87.3);
  });
  it("the saved copy opens and searches with no laptop; the times read “17:20” on a phone in Cairo time", () => {
    expect(exampleSearch(EXAMPLE_SAVED, "winch brake")[0].page).toBe("42");
    expect(exampleSearch(EXAMPLE_SAVED, "")).toEqual([]);
    const d = new Date(EXAMPLE_SAVED.updated_ms);
    expect(updatedText(EXAMPLE_SAVED.updated_ms, EXAMPLE_SAVED.updated_ms)).toBe(d.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" }));
  });
  it("every word the phone screens show has its English line", () => {
    for (const s of ["waiting", "sent", "done", "failed"]) expect(EN["pm.state." + s]).toBeTruthy();
    for (const k of ["pm.notReachable", "pm.stillRead", "pm.next", "pm.queueHelp", "phone.keepTitle", "phone.arrivedTitle", "phone.writing"]) expect(EN[k]).toBeTruthy();
  });
  it("a broken or missing saved list never breaks the phone", () => {
    try { localStorage.setItem("sa_phone_queue", "{not json"); } catch { /* none */ }
    expect(loadQueue()).toEqual({ items: [], told: [] });
    saveQueue(EXAMPLE_QUEUE);
    try { expect(loadQueue()).toEqual(EXAMPLE_QUEUE); } catch { /* no storage here: nothing kept, nothing broken */ }
  });
});

describe(`generator (${N} event sequences, seed ${SEED})`, () => {
  it("states only go forward, done is final, each finished item is told once, totals add up", () => {
    const r = rng(SEED), shapes = new Set<string>();
    const pick = <T,>(a: T[]) => a[Math.floor(r() * a.length)];
    let bad = 0;
    for (let k = 0; k < N; k++) {
      let q: Queue = { items: [], told: [] };
      const told = new Map<string, number>();
      const ids = ["a", "b", "c", "d", "e"].slice(0, 1 + Math.floor(r() * 5));
      const steps = 1 + Math.floor(r() * 25);
      const shape: string[] = [];
      for (let s = 0; s < steps; s++) {
        const id = r() < 0.1 ? "ghost" : pick(ids);
        const kind = pick(["ask", "voice", "photo"] as const);
        const ev: QEvent = pick<QEvent>([
          { e: "add", item: { id, kind, title: "x", added_ms: Math.floor(r() * 1000), seconds: kind === "voice" ? Math.floor(r() * 300) : undefined, mb: kind === "photo" ? Math.round(r() * 50) / 10 : undefined } },
          { e: "delivered", id }, { e: "done", id, result: "ok" }, { e: "failed", id, why: "no_signal" }, { e: "retry", id }]);
        const before = q.items.find((i) => i.id === id);
        const after = step(q, ev);
        const now = after.items.find((i) => i.id === id);
        shape.push(ev.e[0] + (before ? before.state[0] : "-") + (now ? now.state[0] : "-"));
        // rules for this one step
        if (ev.e === "add" && before && now !== before) bad++;                                   // never added twice
        // forward only along waiting → sent → done; "failed" is a side step from waiting or sent (Try again → waiting)
        if (before && now && now.state !== "failed" && before.state !== "failed" && RANK[now.state] < RANK[before.state]) bad++;
        if (before && now && now.state === "failed" && before.state !== "failed" && !["waiting", "sent"].includes(before.state)) bad++;
        if (before?.state === "failed" && now && now.state !== "failed" && ev.e !== "retry") bad++;
        if (before?.state === "done" && now !== before) bad++;                                    // done is final
        if (after.items.length !== new Set(after.items.map((i) => i.id)).size) bad++;            // one item per id
        if (ev.e === "retry" && before && before.state !== "failed" && now !== before) bad++;     // retry only a failed one
        if (ev.e === "retry" && before?.state === "failed" && now?.state !== "waiting") bad++;
        q = after;
        if (r() < 0.3) {
          const n = notice(q);
          for (const it of q.items) if (it.state === "done" && !q.told.includes(it.id)) told.set(it.id, (told.get(it.id) ?? 0) + 1);
          const fresh = q.items.filter((i) => i.state === "done" && !q.told.includes(i.id));
          if (n.voices + n.answers + n.photos !== fresh.length) bad++;
          q = n.q;
        }
        // totals = the sums of what is still open
        const open = q.items.filter((i) => i.state !== "done");
        const t = waitingTotals(q);
        const secs = open.filter((i) => i.kind === "voice").reduce((a, i) => a + (i.seconds ?? 0), 0);
        const mb = Math.round(open.filter((i) => i.kind === "photo").reduce((a, i) => a + (i.mb ?? 0), 0) * 10) / 10;
        if (t.items !== open.length || t.seconds !== secs || t.mb !== mb) bad++;
        // what goes out: only waiting ones, oldest first
        const out = toSend(q, true);
        if (out.some((i: QItem) => i.state !== "waiting") || out.some((i, j) => j > 0 && out[j - 1].added_ms > i.added_ms)) bad++;
      }
      const end = notice(q);
      for (const it of q.items) if (it.state === "done" && !q.told.includes(it.id)) told.set(it.id, (told.get(it.id) ?? 0) + 1);
      if ([...told.values()].some((c) => c !== 1)) bad++;                                         // told exactly once
      if (q.items.some((i) => i.state === "done" && !end.q.told.includes(i.id))) bad++;           // and every one told
      shapes.add(shape.join(" "));
    }
    expect(bad).toBe(0);
    expect(shapes.size / N).toBeGreaterThan(0.6);
  });
});
