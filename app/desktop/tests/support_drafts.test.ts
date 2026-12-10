// Support drafts by the laptop's model (the screen side): the card says what the AI is doing ("Writing a draft…",
// "Draft needs you: …"), a draft by the AI still asks Send · Edit · Don't send (it is never sent by itself), opening a
// card the AI is on stops it, and "Write a draft with the AI" queues it. The rules themselves are in board.py /
// drafts.py (tested there with 10,000 cases).
import { describe, expect, it } from "vitest";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { BoardCard } from "../src/SupportScreen";
import { aiBusy, aiLine, resetPreview, supDraft, supOpen, supView, type SupCard } from "../src/support";
import { STRINGS } from "../src/i18n";

const text = (h: string) => h.replace(/&#x27;/g, "'").replace(/<option[^>]*>[^<]*<\/option>/g, "").replace(/<[^>]+>/g, " ").replace(/\s+/g, " ").trim();
const noop = () => {};
const card = (c: SupCard) => text(renderToStaticMarkup(createElement(BoardCard, { lang: "en", c, answers: [], onMove: noop, onDecide: noop, onAsk: noop, onApprove: noop })));

describe("AI drafts on the board", () => {
  it("the example still adds up, with the AI's states on the drafts", async () => {
    resetPreview();
    const v = await supView("2026-12-10");
    expect(v.summary.counts).toEqual({ answered: 14, drafts: 11, always: 9, hard: 2, no_reply: 4, emails: 40 });
    const states = v.cards.filter((c) => c.ai).map((c) => c.ai!.state).sort();
    expect(states).toEqual(["done", "done", "done", "done", "done", "done", "needs_you", "queued", "queued", "writing"]);
    // the AI never drafts an always-you email, and nothing it wrote was sent
    expect(v.cards.some((c) => c.kind === "always" && c.ai)).toBe(false);
    expect(v.cards.some((c) => c.ai && c.sent_by)).toBe(false);
  });
  it("each card says what the AI is doing, and a done draft still asks Ali", async () => {
    resetPreview();
    const v = await supView("2026-12-10");
    const by = (s: string) => v.cards.find((c) => c.subject === s)!;
    expect(card(by("Can I share a list with my wife?"))).toContain("Writing a draft…");
    expect(card(by("Can I share a list with my wife?"))).toContain("Write it myself");
    expect(card(by("Can I share a list with my wife?"))).not.toContain("Write a draft with the AI");
    const done = card(by("Where is the weekly habits chart?"));
    expect(done).toContain("Draft by the AI");
    expect(done).toContain("Send"); expect(done).toContain("Don't send");
    const bad = card(by("Does the widget work on Android 14?"));
    expect(bad).toContain("Draft needs you: it wrote numbers that are not in the email (15)");
    expect(bad).toContain("Write a draft with the AI");
    expect(bad).not.toMatch(/\bSend\b(?! this)/);
    expect(card(by("Can I set a reminder 2 days before a task?"))).toContain("The AI writes a draft when the laptop is free");
  });
  it("opening a card stops the AI; asking again queues it", async () => {
    resetPreview();
    let v = await supView("2026-12-10");
    const w = v.cards.find((c) => c.ai?.state === "writing")!;
    expect(aiBusy(w)).toBe(true);
    await supOpen(w.id);
    v = await supView("2026-12-10");
    const s = v.cards.find((c) => c.id === w.id)!;
    expect(s.ai!.state).toBe("stopped");
    expect(aiLine(s)).toBeNull();
    await supDraft(w.id);
    v = await supView("2026-12-10");
    expect(v.cards.find((c) => c.id === w.id)!.ai!.state).toBe("queued");
    await expect(supDraft("p0")).rejects.toBe("not_a_draft"); // always-you: never for the AI
  });
  it("new lines are English with their placeholders", () => {
    for (const k of ["sup.ai.queued", "sup.ai.writing", "sup.ai.done", "sup.ai.needs_you", "sup.myself", "sup.queuedNote"] as const) expect(STRINGS.en[k]).toBeTruthy();
    expect(STRINGS.en["sup.ai.needs_you"]).toContain("{why}");
  });
});
