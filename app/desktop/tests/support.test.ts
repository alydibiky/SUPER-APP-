// Support helper screen (SU-U1…SU-U4): the example adds up (14 + 11 + 9 + 2 + 4 = 40), the screen's move and count
// rules are the same as board.py's (checked against the real helper on random cards), and the cards show exactly
// the buttons Ali agreed: an "always you" card is never sent or dragged to Answered; drafts ask Send · Edit · Don't send.
import { describe, expect, it } from "vitest";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { BoardCard, MorningCard, kindLine } from "../src/SupportScreen";
import { COLUMNS, TRUST, canMove, resetPreview, summarize, supDecide, supMove, supView, yesterdayOf, type Kind, type SupCard } from "../src/support";
import { STRINGS, arabicLater } from "../src/i18n";

const text = (h: string) => h.replace(/&#x27;/g, "'").replace(/&quot;/g, '"').replace(/<option[^>]*>[^<]*<\/option>/g, "").replace(/<[^>]+>/g, " ").replace(/\s+/g, " ").trim();
const noop = () => {};

describe("support example", () => {
  it("adds up exactly as on the agreed page", async () => {
    resetPreview();
    const v = await supView("2026-12-10");
    const n = v.summary.counts;
    expect(n).toEqual({ answered: 14, drafts: 11, always: 9, hard: 2, no_reply: 4, emails: 40 });
    expect(v.cards.filter((c) => c.column === "needs_you")).toHaveLength(11);
    expect(v.summary.waiting).toHaveLength(22);
    expect(TRUST).toBe(20);
  });
  it("an always-you card can't be dragged into Answered; Don't send resets the count", async () => {
    resetPreview();
    await expect(supMove("p0", "answered")).rejects.toBe("always_you");
    await supMove("p0", "drafts");
    const v = await supView("2026-12-10");
    const dm = v.cards.find((c) => c.answer === "a2" && c.column === "drafts")!;
    await expect(supDecide(dm.id, "send", null, "2026-12-10")).rejects.toBe("sending_off"); // the example is reading only
    await supDecide(dm.id, "dont", null, "2026-12-10");
    const after = await supView("2026-12-10");
    expect(after.answers.find((a) => a.id === "a2")!.ok).toBe(0);
    expect(after.cards.find((c) => c.id === dm.id)!.column).toBe("needs_you");
  });
  it("yesterday", () => {
    expect(yesterdayOf("2026-12-10")).toBe("2026-12-09");
    expect(yesterdayOf("2027-01-01")).toBe("2026-12-31");
    expect(yesterdayOf("2028-03-01")).toBe("2028-02-29");
  });
});

// node's own modules, without node's type package (the app's tsconfig is for the browser)
type Node = { execFileSync: (f: string, a: string[], o: object) => string };
const node = async (): Promise<Node> => (await import(/* @vite-ignore */ "node:" + "child_process")) as unknown as Node;
const env = (globalThis as unknown as { process: { env: Record<string, string | undefined> } }).process.env;

// the same rules as board.py, checked against the real helper on 300 random cards
const KINDS: Kind[] = ["always", "hard", "draft", "approved", "auto", "no_reply", "ali"];
function rnd(seed: number) { let s = seed; return () => { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return ((s >>> 0) % 1000) / 1000; }; }
describe("same rules as board.py", () => {
  it("move and the morning counts", async () => {
    const { execFileSync } = await node();
    const r = rnd(20261210);
    const pick = <T,>(xs: T[]) => xs[Math.floor(r() * xs.length)];
    const cards: SupCard[] = [];
    for (let i = 0; i < 300; i++) {
      const column = pick(COLUMNS);
      cards.push({ id: "c" + i, from: "x", subject: "s", body: "b", at: pick(["2026-12-09T09:00", "2026-12-08T23:59", "2026-12-09T00:00"]), column, kind: pick(KINDS),
        reasons: [], evidence: [], answer: null, draft: "", sent_by: column === "answered" ? pick(["ali", "rule", null]) : null, sent_text: "", ask_claude: false, trust: null });
    }
    const state = { emails: Object.fromEntries(cards.map((c) => [c.id, c])), order: cards.map((c) => c.id), answers: {} };
    // Windows (CI run 48596744136): there is no "python3" there, and a URL path reads "/D:/a/…" (that leading "/" breaks it)
    const win = (globalThis as unknown as { process: { platform: string } }).process.platform === "win32";
    const py = env.SUPERAPP_PYTHON ?? (win ? "python" : "python3");
    const raw = decodeURIComponent(new URL("../../sidecar/support/board.py", import.meta.url).pathname);
    const board = win ? raw.replace(/^\/([A-Za-z]:)/, "$1") : raw;
    const call = (req: object) => JSON.parse(execFileSync(py, [board], { input: JSON.stringify({ ...req, state }), encoding: "utf8" }));
    expect(call({ cmd: "summary", day: "2026-12-09" }).out.counts).toEqual(summarize(cards, "2026-12-09").counts);
    let checked = 0;
    for (const c of cards.slice(0, 60)) for (const to of COLUMNS) {
      if (c.column === to) continue;
      const res = call({ cmd: "move", id: c.id, to });
      expect([c.id, to, res.ok]).toEqual([c.id, to, canMove(c, to)]);
      checked++;
    }
    expect(checked).toBeGreaterThan(150);
  }, 60_000);
});

describe("cards", () => {
  const base: SupCard = { id: "m1", from: "Mona K.", subject: "I was charged twice this month", body: "", at: "2026-12-09T09:00", column: "needs_you", kind: "always",
    reasons: ["money"], evidence: [], answer: null, draft: "", sent_by: null, sent_text: "", ask_claude: false, trust: null };
  const card = (c: SupCard) => renderToStaticMarkup(createElement(BoardCard, { lang: "en", c, answers: [{ id: "a1", name: "Move a task", text: "x", keys: [], ok: 7, alone: 0, stopped: false }], onMove: noop, onDecide: noop, onAsk: noop, onApprove: noop }));
  it("always you: no Send, can't be moved to Answered or No reply", () => {
    const h = card(base);
    expect(text(h)).toContain("Mona K. Always you · money I was charged twice this month");
    expect(h).not.toContain("sup-send-");
    expect(h).toContain("sup-write-m1");
    const opts = [...h.matchAll(/<option value="(\w*)"/g)].map((m) => m[1]);
    expect(opts).toEqual(["", "drafts"]);
  });
  it("a draft asks Send · Edit · Don't send; an approved one shows its count of 20", () => {
    const d = card({ ...base, id: "d1", column: "drafts", kind: "approved", reasons: [], answer: "a1", trust: 7, draft: "Press and hold the task." });
    expect(text(d)).toContain("“Move a task” · 7 of 20");
    for (const k of ["sup-send-d1", "sup-edit-d1", "sup-dont-d1"]) expect(d).toContain(k);
    expect(text(d)).toContain("Send Edit Don't send");
  });
  it("hard: Ask Claude", () => {
    const h = card({ ...base, id: "h1", kind: "hard", reasons: [], ask_claude: true });
    expect(text(h)).toContain("Hard");
    expect(h).toContain("sup-ask-h1");
  });
  it("kind lines", () => {
    expect(kindLine("en", { ...base, reasons: ["money", "angry"] }, [])).toBe("Always you · money · angry");
  });
});

describe("morning card (DS1)", () => {
  it("shows yesterday's counts that add up, and the ones waiting", async () => {
    resetPreview();
    const v = await supView("2026-12-10");
    const h = renderToStaticMarkup(createElement(MorningCard, { lang: "en", v, onOpen: noop, onHide: noop }));
    expect(text(h)).toContain("Attune support · yesterday Answered (approved) 14 Drafts waiting 11 Always you 9 Hard 2 No reply needed 4 Emails 40");
    expect(text(h)).toContain("14 + 11 + 9 + 2 + 4 = 40 · No email is sent for this summary.");
    expect(text(h)).toContain("Still waiting: 22");
  });
  it("new lines are English only (the Arabic later)", () => {
    const keys = Object.keys(STRINGS.en).filter((k) => k.startsWith("sup.") || k === "feat.support");
    expect(keys.length).toBeGreaterThan(60);
    for (const k of keys) expect(STRINGS.ar).not.toHaveProperty(k);
    expect(arabicLater()).toEqual(expect.arrayContaining(keys));
  });
});
