// HS2 + HS5 UI pieces: the tag under the ink and the ink's menu draw exactly what inkState.ts decided, in English
// (new lines are English only; CLAUDE.md 2026-12-05), and a press on them never reaches the page (no stray stroke).
import { describe, expect, it } from "vitest";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { InkMenu, InkTag } from "../src/InkTag";
import { STRINGS, arabicLater } from "../src/i18n";
import { DRAW_COLORS } from "../src/ink";

const noop = () => {};
const tag = (t: "reading" | "cant_read" | "model_off" | null) => renderToStaticMarkup(createElement(InkTag, { lang: "en", tag: t, onType: noop, onAgain: noop, onModels: noop }));
const text = (html: string) => html.replace(/&#x27;/g, "'").replace(/<[^>]+>/g, " ").replace(/\s+/g, " ").trim();

describe("InkTag", () => {
  it("HS-U1 Reading…", () => {
    const h = tag("reading");
    expect(text(h)).toBe("Reading…");
    expect(h).toContain('data-tag="reading"');
    expect(h).not.toContain("<button");
    expect(h).toContain('class="inktag"');
  });
  it("HS-U2 Couldn't read · Type it · Try again (two buttons, the warm colour)", () => {
    const h = tag("cant_read");
    expect(text(h)).toBe("Couldn't read · Type it · Try again");
    expect(h).toContain('class="inktag bad"');
    expect(h.match(/<button/g)).toHaveLength(2);
    expect(h).toContain('data-testid="pdf-ink-type"');
    expect(h).toContain('data-testid="pdf-ink-again"');
  });
  it("HS-U3 Waiting for the Photos model · Turn it on", () => {
    const h = tag("model_off");
    expect(text(h)).toBe("Waiting for the Photos model · Turn it on");
    expect(h.match(/<button/g)).toHaveLength(1);
    expect(h).toContain('data-testid="pdf-ink-models"');
  });
  it("HS-U4 a drawing / a read ink: no tag at all", () => {
    expect(tag(null)).toBe("");
  });
  it("Arabic screen: the new lines show their English for now (listed for the Arabic pass)", () => {
    const ar = renderToStaticMarkup(createElement(InkTag, { lang: "ar", tag: "cant_read", onType: noop, onAgain: noop, onModels: noop }));
    expect(text(ar)).toBe("Couldn't read · Type it · Try again");
    for (const k of ["pdf.ink.reading", "pdf.ink.cant", "pdf.ink.type", "pdf.ink.again", "pdf.ink.waiting", "pdf.ink.turn_on", "pdf.ink.to_text", "pdf.ink.menu"]) {
      expect(k in STRINGS.en).toBe(true);
      expect(arabicLater()).toContain(k);
    }
  });
});

describe("InkMenu (HS-U5)", () => {
  const menu = (canTurn: boolean, color = "#dc2626") => renderToStaticMarkup(createElement(InkMenu, { lang: "en", canTurn, color, onColour: noop, onTurn: noop, onErase: noop, onClose: noop }));
  it("Change colour · Turn into text (highlighted) · Erase, as in the mock-up", () => {
    const h = menu(true);
    expect(text(h)).toBe("Change colour Aa Turn into text Erase");
    expect(h).toContain('role="menu"');
    expect(h).toContain('aria-label="Ink"');
    expect(h.match(/role="menuitem"/g)).toHaveLength(2);
    expect(h).not.toContain("disabled");
  });
  it("Change colour offers the Draw tool's four colours (the same list), the ink's own one marked", () => {
    const h = menu(true, "#dc2626");
    const sw = [...h.matchAll(/role="menuitemradio" aria-checked="(true|false)"[^>]*style="background:(#[0-9a-f]{6})"[^>]*aria-label="(\w+)"/g)].map((m) => [m[2], m[1], m[3]]);
    expect(sw).toEqual(DRAW_COLORS.map((c, i) => [c, String(c === "#dc2626"), ["Blue", "Black", "Red", "Green"][i]]));
    expect(h).toContain('aria-label="Change colour"');
    for (const k of ["pdf.ink.colour", "pdf.col.blue", "pdf.col.black", "pdf.col.red", "pdf.col.green"]) expect(arabicLater()).toContain(k);
  });
  it("off while the ink is being read or already has its card", () => {
    expect(menu(false)).toMatch(/<button[^>]*disabled=""[^>]*data-testid="pdf-ink-turn"/);
  });
});
