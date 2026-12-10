// Attune link screen (AT-U1…AT-U6): the agreed example adds up (1,250 + 2,370 + 480 = 4,100; 6,200 + 4,100 = 10,300;
// 12,000 − 10,300 = 1,700), a card whose numbers don't add up is never shown, money asks with Send / Not now, and
// the photo stays unless ticked.
import { describe, expect, it } from "vitest";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { AskCard } from "../src/AttuneSection";
import { addsUp, atAnswer, atRules, atView, money, piastres, resetPreview, type BudgetBody } from "../src/attune";
import { STRINGS, arabicLater } from "../src/i18n";

const text = (h: string) => h.replace(/&#x27;/g, "'").replace(/<[^>]+>/g, " ").replace(/\s+/g, " ").trim();
const noop = () => {};

describe("attune example", () => {
  it("adds up as on the agreed page", async () => {
    resetPreview();
    const v = await atView();
    expect(v.asks).toHaveLength(4);
    expect(v.asks.filter((a) => a.msg.kind === "receipt").reduce((s, a) => s + piastres(a.msg.body.amount as string), 0)).toBe(410_000);
    const b = v.asks.find((a) => a.msg.kind === "budget")!.msg.body as unknown as BudgetBody;
    expect(addsUp(b)).toBe(true);
    expect(addsUp({ ...b, left: "1,700.01" })).toBe(false);
    expect(addsUp({ ...b, spent_now: "10,299.00", left: "1,701.00" })).toBe(false);
    expect([money(piastres("12,000.00")), money(170_050), money(-30_000)]).toEqual(["12,000", "1,700.50", "−300"]);
    expect(v.counts).toEqual({ tasks: 5, budgets: 1, receipts: 3 });
    expect(v.rules).toEqual({ on: true, tasks: "by_themselves", budgets: "ask", receipts: "ask" });
  });
  it("the stop switch: no Send while stopped", async () => {
    resetPreview();
    const v = await atView();
    await atRules({ ...v.rules, on: false });
    await expect(atAnswer(v.asks[0].msg.id, true, false)).rejects.toBe("link_off");
    await atRules({ ...v.rules, on: true });
    expect((await atAnswer(v.asks[0].msg.id, true, false)).asks).toHaveLength(3);
  });
});

describe("ask cards", () => {
  it("a receipt: its numbers, the photo stays unless ticked", async () => {
    resetPreview();
    const v = await atView();
    const h = renderToStaticMarkup(createElement(AskCard, { lang: "en", a: v.asks[0], i: 1, n: 4, onAnswer: noop }));
    expect(text(h)).toBe("Send to Attune? 1 of 4 Receipt “Safety shoes ×4” · 2,370 EGP → Site materials Send the photo too The photo stays on the laptop Send Not now");
  });
  it("a budget: each line, and never shown when the sums are wrong", async () => {
    resetPreview();
    const v = await atView();
    const a = v.asks.find((x) => x.msg.kind === "budget")!;
    const h = text(renderToStaticMarkup(createElement(AskCard, { lang: "en", a, i: 4, n: 4, onAnswer: noop })));
    expect(h).toContain("Budget · Site materials (Dec) 12,000 EGP Spent before 6,200 + Diesel, Sokhna site 1,250 + Safety shoes ×4 2,370 + Lunch for the crew 480 Spent now · left 10,300 · 1,700");
    const bad = { ...a, msg: { ...a.msg, body: { ...a.msg.body, left: "1,800.00" } } };
    const hb = renderToStaticMarkup(createElement(AskCard, { lang: "en", a: bad, i: 4, n: 4, onAnswer: noop }));
    expect(hb).toContain("at-bad");
    expect(hb).not.toContain("at-send");
  });
  it("new lines are English only", () => {
    const keys = Object.keys(STRINGS.en).filter((k) => k.startsWith("at."));
    expect(keys.length).toBeGreaterThan(30);
    for (const k of keys) expect(STRINGS.ar).not.toHaveProperty(k);
    expect(arabicLater()).toEqual(expect.arrayContaining(keys));
  });
});

describe("Attune questions answered by the laptop's model", () => {
  it("lists the last answers with a count", async () => {
    const { AttuneQuestions } = await import("../src/AttuneSection");
    const { qState } = await import("../src/attune");
    resetPreview();
    const v = await atView();
    expect(v.answered).toBe(v.questions!.filter((q) => q.state === "answered").length);
    expect(v.waiting).toBe(v.questions!.filter((q) => q.state === "waiting" || q.state === "writing").length);
    const h = text(renderToStaticMarkup(createElement(AttuneQuestions, { lang: "en", qs: v.questions!, answered: v.answered!, waiting: v.waiting! })));
    expect(h).toContain("Questions from Attune · 3 answered");
    expect(h).toContain("1 waiting");
    expect(h).toContain("Attune can't search your files");
    expect(h).toContain("A crane lifts and moves a load sideways");
    expect(qState(v.questions![0])).toBe("at.q.waiting");
    expect(text(renderToStaticMarkup(createElement(AttuneQuestions, { lang: "en", qs: [], answered: 0, waiting: 0 })))).toContain("No questions from Attune yet.");
    expect(STRINGS.en["at.q.title"]).toContain("{n}");
  });
});
