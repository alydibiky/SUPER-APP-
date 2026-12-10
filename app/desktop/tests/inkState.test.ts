// HS2 + HS5 (HS-U1..U6): what each ink shows is decided in ONE place, src/inkState.ts. Examples first (reading /
// read / couldn't read / model off / drawing / turn into text / try again / type it), then a generator: random
// sequences of ink events (write, the model's answers, Turn into text, Try again, Type it, model on, delete a card,
// erase, close and open) run through the module the way the screen runs them, checked against a plain step-by-step
// record of what Ali should see. 2,500 per run; INKS_N=10000 for the full run, INKS_SEED for a held-out set.
// Broken versions of the module must be caught (a generator that passes everything proves nothing).
import { describe, expect, it } from "vitest";
import { DRAW_COLORS, INK_TRIES } from "../src/ink";
import * as S from "../src/inkState";
import type { Live, LiveMap } from "../src/inkState";
import type { Mark, Note } from "../src/pdf";

const env = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env ?? {};
const N = Number(env.INKS_N ?? 2500);
const SEED = Number(env.INKS_SEED ?? 4711);
function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }
const ink = (id: string, over: Partial<Mark> = {}): Mark => ({ id, kind: "ink", page: 0, color: "#1d4ed8", width: 1.6, strokes: [[[520, 100], [530, 104]]], ...over });
const card = (inkId: string, id = "n-" + inkId): Note => ({ id, text: "x", label: "", ink: inkId, anchor: { page: 0, start: 0, end: 1, quote: "", prefix: "", suffix: "", page_sha: "" } });

describe("examples", () => {
  it("HS-U1 reading shows the tag; the card replaces it", () => {
    const m = ink("i1");
    expect(S.inkView(m, [], { s: "reading", asked: false })).toEqual({ tag: "reading", card: false, canTurn: false });
    expect(S.inkView(m, [], { s: "queued", asked: true }).tag).toBe("reading");
    expect(S.inkView({ ...m, read: "note" }, [card("i1")], { s: "reading", asked: false })).toEqual({ tag: null, card: true, canTurn: false });
    expect(S.inkOutcome(null, false, 0)).toEqual({ read: "note", live: null, card: true, retryMs: null });
  });
  it("HS-U2 couldn't read → tag with Type it / Try again; Try again reads it once more", () => {
    const o = S.inkOutcome("Error: cant_read", false, 0);
    expect(o).toEqual({ read: "cant_read", live: null, card: false, retryMs: null });
    const m = ink("i1", { read: "cant_read" });
    expect(S.inkView(m, [], undefined)).toEqual({ tag: "cant_read", card: false, canTurn: true });
    const l = S.ask({}, m, []);
    expect(l.i1).toEqual({ s: "queued", asked: true });
    expect(S.nextToRead([m], [], l)).toEqual({ m, asked: true });
    expect(S.nextToRead([m], [], {})).toBeNull(); // not read again by itself
    // Type it: an empty card linked to the ink → the tag goes, the ink stays
    expect(S.inkView({ ...m, read: "typed" }, [card("i1")], undefined)).toEqual({ tag: null, card: true, canTurn: false });
  });
  it("HS-U3 model off → waiting tag; read by itself only when a Photos model CAME on", () => {
    const o = S.inkOutcome("no_model", false, 3);
    expect(o.live).toEqual({ s: "model_off", asked: false });
    expect(o.read).toBeUndefined(); // nothing saved: it was never read
    const m = ink("i1");
    const live: LiveMap = { i1: o.live! };
    expect(S.inkView(m, [], live.i1).tag).toBe("model_off");
    expect(S.nextToRead([m], [], live)).toBeNull(); // not asked again and again
    expect(S.modelOn(live).i1).toEqual({ s: "queued", asked: false });
    expect(S.nextToRead([m], [], S.modelOn(live))?.m.id).toBe("i1");
    const view = (model: string | null, state: string) => ({ plans: [{ job: "General", model: "a" }, { job: "Photos", model }], items: [{ id: "a", state: "loaded" }, { id: "brain", state }] });
    expect(S.photosKey(view(null, "loaded"))).toBe("");
    expect(S.photosKey(view("brain", "downloading"))).toBe("");
    expect(S.photosKey(view("brain", "installed"))).toBe("brain:installed");
    expect(S.modelCameOn("", "brain:installed")).toBe(true); // downloaded since
    expect(S.modelCameOn("brain:installed", "brain:installed")).toBe(false); // there but would not load: no loop
    expect(S.modelCameOn("brain:installed", "brain:loaded")).toBe(true); // Ali turned it on in Models
    expect(S.modelCameOn("brain:loaded", "")).toBe(false);
  });
  it("HS-U4 a drawing gets no tag and no card", () => {
    const o = S.inkOutcome("not_writing", false, 0);
    expect(o).toEqual({ read: "not_writing", live: null, card: false, retryMs: null });
    expect(S.inkView(ink("i1", { read: "not_writing" }), [], undefined)).toEqual({ tag: null, card: false, canTurn: true });
  });
  it("HS-U5 Turn into text works on a drawing, on ink it couldn't read and on old ink; then not_writing = couldn't read", () => {
    for (const read of ["not_writing", "cant_read", undefined] as const) {
      const m = ink("i1", { read });
      const l = S.ask({}, m, []);
      expect(S.inkView(m, [], l.i1).tag).toBe("reading");
      expect(S.nextToRead([m], [], l)?.asked).toBe(true);
    }
    expect(S.inkOutcome("not_writing", true, 0).read).toBe("cant_read");
    // not offered while it is read, nor once it has its card
    const m = ink("i1");
    const reading: LiveMap = { i1: { s: "reading", asked: false } };
    expect(S.ask(reading, m, [])).toBe(reading);
    expect(S.ask({}, m, [card("i1")])).toEqual({});
    // asked ink goes before new ink
    expect(S.nextToRead([ink("i0"), ink("i2", { read: "not_writing" })], [], { i2: { s: "queued", asked: true } })?.m.id).toBe("i2");
  });
  it("busy / engine starting → still Reading…, tried again later; after INK_TRIES → couldn't read", () => {
    const o = S.inkOutcome("busy", false, 0, 1000);
    expect(o.live).toEqual({ s: "queued", asked: false, after: 6000 });
    expect(o.retryMs).toBe(5000);
    const m = ink("i1");
    expect(S.nextToRead([m], [], { i1: o.live! }, 2000)).toBeNull(); // waits its turn
    expect(S.nextToRead([m], [], { i1: o.live! }, 6000)?.m.id).toBe("i1");
    expect(S.inkOutcome("not_ready", false, INK_TRIES).live).toEqual({ s: "failed", asked: false });
    expect(S.inkView(m, [], { s: "failed", asked: false }).tag).toBe("cant_read");
  });
  it("the tag sits under the ink and on the page; the press finds ink only", () => {
    const r = S.tagPlace(ink("i1", { strokes: [[[520, 100], [560, 110]]] }), 595); // markBox adds the pen width (1.6)
    expect(r.top).toBeCloseTo(114.6); expect(r.right).toBeCloseTo(33.4); expect(r.left).toBeUndefined();
    const l = S.tagPlace(ink("i1", { strokes: [[[10, 100], [40, 110]]] }), 595);
    expect(l.left).toBeCloseTo(8.4); expect(l.right).toBeUndefined();
    expect(S.tagPlace(ink("i1", { strokes: [[[0, 0], [599, 5]]] }), 595).right).toBe(2);
    const hl: Mark = { id: "h", kind: "highlight", page: 0, color: "#ff0", rects: [[500, 90, 590, 120]] };
    expect(S.inkAt([ink("i1"), hl], 0, 525, 102)?.id).toBe("i1");
    expect(S.inkAt([hl], 0, 525, 102)).toBeNull();
    expect(S.inkAt([ink("i1")], 1, 525, 102)).toBeNull();
  });
  it("HS5 Change colour: only the colour changes; strokes, reading and card stay (not read again)", () => {
    const m = ink("i1", { read: "note" }), d = ink("i2", { read: "not_writing" });
    const hl: Mark = { id: "h", kind: "highlight", page: 0, color: "#facc15", rects: [[1, 1, 2, 2]] };
    const out = S.recolour([m, d, hl], "i1", "#dc2626");
    expect(out[0]).toEqual({ ...m, color: "#dc2626" });
    expect(out[0].strokes).toBe(m.strokes); // the very same strokes
    expect(out[1]).toBe(d); expect(out[2]).toBe(hl);
    expect(S.recolour([m], "i1", "#ff00ff")[0]).toBe(m); // only the Draw tool's colours
    expect(S.recolour([hl], "h", "#dc2626")[0]).toBe(hl); // only ink
    expect(S.recolour([m], "i1", m.color)[0]).toBe(m); // same colour: nothing changes
    expect(S.nextToRead(S.recolour([d], "i2", "#111827"), [], {})).toBeNull(); // a drawing is not read again
    expect(S.inkView(S.recolour([m], "i1", "#15803d")[0], [card("i1")], undefined)).toEqual({ tag: null, card: true, canTurn: false });
  });
  it("not ink → nothing", () => {
    expect(S.inkView({ id: "h", kind: "highlight", page: 0, color: "#ff0" }, [], undefined)).toEqual({ tag: null, card: false, canTurn: false });
    expect(S.setLive({}, "x", null)).toEqual({});
  });
});

// ---------- the generator ----------
type Impl = Pick<typeof S, "inkView" | "nextToRead" | "inkOutcome" | "ask" | "modelOn" | "recolour">;
/** Plain record of what Ali should see per ink. */
type Exp = "new" | "reading" | "cant" | "off" | "drawing" | "card" | "plain";
const ANSWERS = ["text", "not_writing", "cant_read", "no_model", "busy", "not_ready", "engine_Timeout", "Error: busy"] as const;
const EVENTS = ["write", "read", "ask", "again", "type", "model_on", "del_card", "erase", "reopen", "write_old", "colour"] as const;

function scenario(seed: number, impl: Impl): { ok: true; shape: string } | { ok: false; why: string } {
  const r = rng(seed);
  const pick = <T,>(a: readonly T[]): T => a[Math.floor(r() * a.length)];
  let marks: Mark[] = [], notes: Note[] = [], live: LiveMap = {}, fails = 0, ids = 0;
  const exp: Record<string, Exp> = {}, askedExp: Record<string, boolean> = {}, strokes: Record<string, string> = {};
  const shape: string[] = [];
  const steps = 3 + Math.floor(r() * 14);
  for (let st = 0; st < steps; st++) {
    const ev = st === 0 ? "write" : pick(EVENTS);
    const inks = marks.filter((m) => m.kind === "ink");
    const some = inks.length ? pick(inks) : null;
    shape.push(ev);
    if (ev === "write" || ev === "write_old") { // new ink; "old" = drawn before this feature (no read, from the file)
      const id = "i" + ++ids;
      const pts = Array.from({ length: 2 + Math.floor(r() * 6) }, () => [Math.round(r() * 595), Math.round(r() * 842)]);
      marks = [...marks, ink(id, { strokes: [pts] })];
      if (r() < 0.2) marks = [...marks, { id: "h" + ids, kind: "highlight", page: 0, color: "#ff0", rects: [[10, 10, 50, 20]] }];
      exp[id] = "new"; strokes[id] = JSON.stringify(pts);
    } else if (ev === "read") { // the screen's loop: pick the next ink, read it, apply the answer
      const p = impl.nextToRead(marks, notes, live);
      if (!p) { shape.push("none"); continue; }
      const e0 = exp[p.m.id];
      if (!(e0 === "new" || (e0 === "reading"))) return { ok: false, why: `picked ${p.m.id} while it should be ${e0}` };
      const anyAsked = marks.some((m) => exp[m.id] === "reading" && askedExp[m.id]);
      if (anyAsked && !p.asked) return { ok: false, why: "an ink Ali asked for waited behind new ink" };
      if (p.asked !== !!askedExp[p.m.id]) return { ok: false, why: `asked flag lost for ${p.m.id}` };
      live = S.setLive(live, p.m.id, { s: "reading", asked: p.asked });
      if (impl.inkView(p.m, notes, live[p.m.id]).tag !== "reading") return { ok: false, why: "no Reading… tag while it is read" };
      const a = pick(ANSWERS);
      shape.push(a);
      const o = impl.inkOutcome(a === "text" ? null : a, p.asked, fails);
      fails = o.retryMs !== null ? fails + 1 : 0;
      live = S.setLive(live, p.m.id, o.live);
      if (o.read) marks = marks.map((x) => (x.id === p.m.id ? { ...x, read: o.read } : x));
      if (o.card) notes = [...notes, card(p.m.id, "n" + ++ids)];
      // what Ali should see now (written out plainly, not with the module)
      const id = p.m.id;
      if (a === "text") exp[id] = "card";
      else if (a === "not_writing") exp[id] = askedExp[id] ? "cant" : "drawing";
      else if (a === "cant_read") exp[id] = "cant";
      else if (a === "no_model") exp[id] = "off";
      else exp[id] = o.retryMs === null ? "cant" : "reading"; // tries used up → couldn't read; else still reading
      if (exp[id] !== "reading" && exp[id] !== "off") askedExp[id] = false;
    } else if ((ev === "ask" || ev === "again") && some) { // Turn into text (menu) / Try again (tag)
      const e0 = exp[some.id];
      if (ev === "again" && e0 !== "cant") { shape.push("skip"); continue; } // Try again is only on the "Couldn't read" tag
      const before = live;
      live = impl.ask(live, some, notes);
      if (e0 === "card" || e0 === "reading") { if (live !== before && JSON.stringify(live) !== JSON.stringify(before)) return { ok: false, why: `Turn into text changed ${e0} ink` }; }
      else { exp[some.id] = "reading"; askedExp[some.id] = true; fails = 0; }
    } else if (ev === "type" && some) { // Type it, on the "Couldn't read" tag only
      if (exp[some.id] !== "cant") { shape.push("skip"); continue; }
      live = S.setLive(live, some.id, null);
      marks = marks.map((x) => (x.id === some.id ? { ...x, read: "typed" } : x));
      notes = [...notes, { ...card(some.id, "n" + ++ids), text: "" }];
      exp[some.id] = "card"; askedExp[some.id] = false;
    } else if (ev === "colour" && some) { // HS5 Change colour, at any moment (even while it is read)
      const c = pick(DRAW_COLORS), before = some, links = JSON.stringify(notes), prev = marks;
      marks = impl.recolour(marks, some.id, c);
      if (marks.length !== prev.length || marks.some((m, i) => m.id !== some.id && m !== prev[i])) return { ok: false, why: "another mark changed" };
      const after = marks.find((m) => m.id === some.id)!;
      if (after.color !== c) return { ok: false, why: "the colour did not change" };
      if (after.read !== before.read || after.page !== before.page || after.width !== before.width) return { ok: false, why: "Change colour changed what the model said" };
      if (JSON.stringify(notes) !== links) return { ok: false, why: "Change colour touched a card" };
    } else if (ev === "model_on") {
      live = impl.modelOn(live);
      for (const id of Object.keys(exp)) if (exp[id] === "off") exp[id] = "reading";
    } else if (ev === "del_card" && some) {
      if (exp[some.id] !== "card") { shape.push("skip"); continue; }
      notes = notes.filter((n) => n.ink !== some.id);
      exp[some.id] = "plain";
    } else if (ev === "erase" && some) { // the only way ink goes
      marks = marks.filter((m) => m.id !== some.id); notes = notes.filter((n) => n.ink !== some.id);
      live = S.setLive(live, some.id, null);
      delete exp[some.id]; delete strokes[some.id];
    } else if (ev === "reopen") { // close and open: what is on screen now goes; what is saved with the PDF stays
      live = {}; fails = 0;
      for (const m of marks.filter((x) => x.kind === "ink")) {
        const card1 = notes.some((n) => n.ink === m.id);
        exp[m.id] = card1 ? "card" : m.read === "cant_read" ? "cant" : m.read === "not_writing" ? "drawing" : m.read ? "plain" : "new";
        askedExp[m.id] = false;
      }
    } else { shape.push("skip"); continue; }
    // after every step: what each ink shows = the plain record
    for (const m of marks) {
      if (m.kind !== "ink") { const v = impl.inkView(m, notes, live[m.id]); if (v.tag || v.card || v.canTurn) return { ok: false, why: "a highlight got a tag" }; continue; }
      const v = impl.inkView(m, notes, live[m.id]);
      const e = exp[m.id];
      const want = e === "reading" ? "reading" : e === "cant" ? "cant_read" : e === "off" ? "model_off" : null;
      if (v.tag !== want) return { ok: false, why: `step ${st} ${ev}: ${m.id} shows ${v.tag}, should be ${want} (${e})` };
      if (v.card !== (e === "card")) return { ok: false, why: `${m.id} card ${v.card}, should be ${e}` };
      if (v.tag && v.card) return { ok: false, why: "tag and card together" };
      if (v.canTurn !== !(e === "card" || e === "reading")) return { ok: false, why: `${m.id} Turn into text ${v.canTurn} while ${e}` };
      if (notes.filter((n) => n.ink === m.id).length > 1) return { ok: false, why: `${m.id} has two cards` };
      if (JSON.stringify(m.strokes![0]) !== strokes[m.id]) return { ok: false, why: `${m.id}: the ink changed (HS-U6)` };
    }
    if (marks.filter((m) => m.kind === "ink").length !== Object.keys(exp).length) return { ok: false, why: "ink went missing (HS-U6)" };
  }
  return { ok: true, shape: shape.slice(0, 10).join(" ") };
}

function run(n: number, seed: number, impl: Impl) {
  let ok = 0; const shapes = new Set<string>(); const bad: string[] = [];
  for (let i = 0; i < n; i++) {
    const res = scenario(seed * 100_003 + i, impl);
    if (res.ok) { ok++; shapes.add(res.shape); } else if (bad.length < 3) bad.push(res.why);
  }
  return { ok, shapes: shapes.size / Math.max(1, ok), bad };
}

const good: Impl = S;
describe(`generator: ${N} random ink-event sequences (seed ${SEED})`, () => {
  it("every step shows what Ali should see", () => {
    const g = run(N, SEED, good);
    console.log(`inkState generator: ${g.ok}/${N} right, ${(g.shapes * 100).toFixed(0)} % different shapes`, g.bad);
    expect(g.bad).toEqual([]);
    expect(g.ok).toBe(N);
    expect(g.shapes).toBeGreaterThanOrEqual(0.6);
  });
  it("broken versions are caught", () => {
    const broken: [string, Impl][] = [
      ["Try again does nothing on ink it couldn't read", { ...good, ask: (l, m, n) => (m.read === "cant_read" ? l : S.ask(l, m, n)) }],
      ["the card does not replace the tag", { ...good, inkView: (m, n, l) => { const v = S.inkView(m, n, l), t = S.inkView({ ...m, read: m.read === "typed" ? "cant_read" : m.read }, [], l).tag; return v.card ? { ...v, tag: t } : v; } }],
      ["Turn into text ignored (not_writing = drawing even when asked)", { ...good, inkOutcome: (e, _a, t, now) => S.inkOutcome(e, false, t, now) }],
      ["model off ink read again and again", { ...good, nextToRead: (m, n, l, now) => S.nextToRead(m, n, Object.fromEntries(Object.entries(l).map(([k, v]) => [k, v.s === "model_off" ? ({ ...v, s: "queued" } as Live) : v])), now) }],
      ["model on does nothing", { ...good, modelOn: (l) => l }],
      ["a drawing shows Couldn't read", { ...good, inkView: (m, n, l) => (m.read === "not_writing" && !l && !n.some((x) => x.ink === m.id) ? { tag: "cant_read", card: false, canTurn: true } : S.inkView(m, n, l)) }],
      ["Change colour forgets the reading (read again, a second card)", { ...good, recolour: (ms, id, c) => S.recolour(ms, id, c).map((m) => (m.id === id ? { ...m, read: undefined } : m)) }],
      ["Change colour redraws the strokes", { ...good, recolour: (ms, id, c) => S.recolour(ms, id, c).map((m) => (m.id === id ? { ...m, strokes: m.strokes!.map((s) => s.map(([x, y]) => [Math.round(x), Math.round(y) + 1])) } : m)) }],
      ["Turn into text on ink with a card", { ...good, ask: (l, m) => ({ ...l, [m.id]: { s: "queued", asked: true } }) }],
    ];
    for (const [name, impl] of broken) {
      const g = run(Math.min(N, 2500), SEED, impl);
      console.log(`broken "${name}": caught in ${Math.min(N, 2500) - g.ok} of ${Math.min(N, 2500)}`);
      expect(g.ok, name).toBeLessThan(Math.min(N, 2500));
    }
  });
});
