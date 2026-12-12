// The assistant's screen words (DU-U1, DU-U5, DU-U6): the same words the laptop writes (duet.rs / duet_desk.rs),
// times read the way Ali types them, and the preview's buttons on Ali's sample.
import { describe, expect, it } from "vitest";
import { doAsk, duetAnswer, duetRule, duetSet, duetView, sourceName, stopWords } from "../src/duet";
import { doLabel, hhmm, minutes, quietLines } from "../src/duetText";

describe("assistant words", () => {
  it("Stop telling me this: the same rule words as duet.rs", () => {
    expect(stopWords({ kind: "late_invoice", who: "Nile Build", source: "excel" })).toBe("Don't tell me about late invoices from Nile Build");
    expect(stopWords({ kind: "paper_ending", who: "", source: "files" })).toBe("Don't tell me about papers ending (Files)");
    expect(stopWords({ kind: "odd", who: " ", source: "zzz" })).toBe("Don't tell me about messages (the app)");
    expect(sourceName("gmail")).toBe("Gmail");
  });
  it("Do it: the request put in the chat never sends by itself", () => {
    for (const k of ["late_invoice", "rfq", "support", "anything"]) expect(doAsk(k)).toMatch(/show it to me first|help me answer it/);
    expect(doAsk("paper_ending")).toBe("What do I need to do to renew this, and by when? Make me a short checklist.");
  });
  it("button names", () => {
    expect(doLabel("en", { kind: "late_invoice", prepared: null })).toBe("Write the reminder");
    expect(doLabel("en", { kind: "rfq", prepared: { kind: "mail", title: "", detail: "" } })).toBe("Show the draft");
    expect(doLabel("en", { kind: "web_change", prepared: null })).toBe("Help me with this");
  });
  it("times: shown as 07:00, typed as 7:00, 07.00 or ٠٧:٠٠", () => {
    expect(hhmm(420)).toBe("07:00");
    expect(hhmm(1380)).toBe("23:00");
    expect(minutes("7:00")).toBe(420);
    expect(minutes(" 07.30 ")).toBe(450);
    expect(minutes("٢٣:٠٠")).toBe(1380);
    expect(minutes("24:00")).toBeNull();
    expect(minutes("7")).toBeNull();
    expect(quietLines("en", { on: true, night_from: 1380, night_to: 420, friday_from: 690, friday_to: 810 })).toEqual(["Every night 23:00 → 07:00", "Friday 11:30 → 13:30"]);
  });
});

describe("assistant preview (Ali's sample)", () => {
  it("the five messages (website included, LC1), urgent first; buttons change the list and the rules", async () => {
    const v = await duetView();
    expect(v.needs.map((n) => n.title)).toEqual(["Nile Build asked for a price", "Delta Steel Co. hasn't paid", "Insurance ends in 7 days", "Hana (Attune) needs your answer", "Spare-parts supplier portal changed"]);
    expect(v.needs[4].open).toBe("https://parts.example.com/orders");
    expect(v.needs[1].detail).toBe("Invoice INV-2026-0212 · 48,450 EGP (42,500 + VAT 5,950) · 9 days late (due 2 Dec)");
    expect(42500 + 5950).toBe(48450);
    const r = await duetAnswer("d2", "do");
    expect(r.chat).toBe("Delta Steel Co. hasn't paid: Invoice INV-2026-0212 · 48,450 EGP (42,500 + VAT 5,950) · 9 days late (due 2 Dec). (Excel folder: Invoices 2026.xlsx · Dec · G4)\nWrite a polite reminder email for this, with the same numbers. Don't send it; show it to me first.");
    const s = await duetAnswer("d4", "stop");
    expect(s.rule?.words).toBe("Don't tell me about support messages from Hana (Attune)");
    expect((await duetView()).needs.length).toBe(3);
    const after = await duetRule("r3", false);
    expect(after.rules.some((x) => x.id === "r3")).toBe(false);
    expect((await duetSet({ source: "web", watch: false })).sources.web).toBe(false);
  });
});

describe("DA1 drafted reply + DW1 notifications (preview, same rules as duet_desk.rs)", () => {
  it("a draft with a part for Ali to fill opens in the chat; the notification switch is kept", async () => {
    const { duetToast } = await import("../src/duet");
    const v = await duetView();
    const d1 = v.needs.find((x) => x.id === "d1")!;
    expect(d1.prepared?.title).toBe("Gmail · send the reply to Nile Build");
    expect(d1.prepared?.detail.startsWith("To: rfq@nilebuild.example\nSubject: Re: RFQ 100 t crawler")).toBe(true);
    const r = await duetAnswer("d1", "do");
    expect(r.waiting).toBeUndefined();
    expect(r.chat).toContain("Help me fill in the parts marked [Ali: fill in]");
    expect(r.chat).toContain("Our price is [Ali: fill in].");
    expect((await duetToast(false)).toast).toBe(false);
    expect((await duetToast(true)).toast).toBe(true);
  });
});
