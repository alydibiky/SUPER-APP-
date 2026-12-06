// A-U1–U5: the lines of "What happened" and the Backups card (src/actText.ts), Ali's examples + a generator.
import { describe, expect, it } from "vitest";
import type { ActEvent, BackupInfo } from "../src/activity";
import { activityList } from "../src/activity";
import { actAction, actLine, backupError, backupLast, backupRow, byDay, dayHeading, restoreAsk } from "../src/actText";
import { STRINGS } from "../src/i18n";
import store from "../src-tauri/src/activity_store.rs?raw";
import lib from "../src-tauri/src/lib.rs?raw";
import chatRs from "../src-tauri/src/chat.rs?raw";

const strip = (s: string) => s.replace(/[\u2068\u2069]/g, "");
const at = (d: string, hm: string) => Date.parse(`${d}T${hm}:00`);
const NOW = at("2026-12-05", "11:00");
const e = (what: string, text: string, extra: Partial<ActEvent> = {}): ActEvent => ({ ms: at("2026-12-05", "10:42"), kind: "files", what, text, detail: "", money: false, ...extra });
const b = (d: string, hm: string, why = "daily", mb = 3.2): BackupInfo => ({ name: `Super App backup ${d} ${hm.replace(":", "")}.zip`, bytes: Math.round(mb * 1_048_576), manifest: { made_ms: at(d, hm), why, chats: 12, facts: 37, skills: 4, templates: 2 } });

describe("Ali's examples (the approved A4 page)", () => {
  it("lines", () => {
    const q = e("file_made", "Quote Al-Sayer.xlsx", { detail: "5 formulas ✓ · Total 9,834.23 · you tapped Looks right", path: "C:\\x.xlsx" });
    expect(strip(actLine("en", q).main)).toBe("Made Quote Al-Sayer.xlsx");
    expect(strip(actLine("en", q).sub)).toBe("5 formulas ✓ · Total 9,834.23 · you tapped Looks right");
    expect(actAction(q)).toBe("open");
    expect(strip(actLine("en", e("remembered", "LTM 1100 · Kuwait · day rate 1,200 KWD")).main)).toBe("Remembered LTM 1100 · Kuwait · day rate 1,200 KWD");
    expect(actAction(e("remembered", "x", { ids: [3] }))).toBe("undo");
    expect(actAction(e("forgot", "Al-Sayer", { ids: [2, 3] }))).toBe("putback");
    expect(actAction(e("backup", "12 chats"))).toBe(null);
    expect(strip(actLine("en", e("model", "jais-3")).main)).toBe("Switched to the model jais-3");
  });
  it("day headings", () => {
    expect(dayHeading("en", at("2026-12-05", "10:42"), NOW)).toBe("Today · 5 Dec");
    expect(dayHeading("en", at("2026-12-04", "17:05"), NOW)).toBe("Yesterday · 4 Dec");
    expect(dayHeading("en", at("2026-12-02", "09:15"), NOW)).toBe("Wed · 2 Dec");
    expect(dayHeading("en", at("2025-12-31", "09:15"), NOW)).toBe("Wed · 31 Dec 2025");
  });
  it("backups card", () => {
    expect(backupLast("en", [b("2026-12-05", "09:15")], NOW)).toBe("Last: today 09:15 · 12 chats, 37 facts, 4 skills, your templates · 3.2 MB");
    expect(backupLast("en", [], NOW)).toContain("No backup yet");
    expect(backupRow("en", b("2026-12-04", "09:15", "daily", 3.1), NOW)).toBe("yesterday 09:15 · daily · 3.1 MB");
    expect(backupRow("en", b("2026-12-01", "14:20", "before_update"), NOW)).toBe("1 Dec 14:20 · before an update · 3.2 MB");
    expect(restoreAsk("en", b("2026-12-04", "09:15"), NOW)).toBe("Restore the backup of yesterday 09:15?");
    expect(backupError("en", "damaged")).toBe("This backup is damaged, so nothing was changed. Try an older one.");
    expect(backupError("en", "weird")).toBe("The backup couldn't be read or written on this laptop.");
  });
  it("preview filters like Rust: Money shows money lines of any kind", async () => {
    const m = await activityList("money", "");
    expect(m.map((x) => x.what)).toEqual(["file_made", "remembered"]);
    expect((await activityList("all", "al-sayer")).length).toBe(2);
  });
  it("every line has its English", () => {
    for (const w of ["file_made", "code_saved", "remembered", "price_no", "forgot", "web", "model", "backup", "restore", "other"]) expect(STRINGS.en[`happened.${w}` as keyof typeof STRINGS.en]).toContain("{text}");
  });
});

function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }

describe("generator: every line shown once, under the right day, newest first", () => {
  it("2,500 random histories", () => {
    const whats = ["file_made", "code_saved", "remembered", "price_no", "forgot", "web", "model", "backup", "restore", "something_new"];
    const texts = ["Quote Al-Sayer.xlsx", "عرض سعر.docx", "LTM 1100 · 1,200 KWD", "الساير", "  spaces  ", "\u200fRTL mark", "jais-3", "🏗️ crane"];
    const bad: string[] = [];
    const shapes = new Set<string>();
    for (let i = 0; i < 2500; i++) {
      const r = rng(i + 11);
      const n = Math.floor(r() * 30);
      const list: ActEvent[] = Array.from({ length: n }, (_, k) => {
        const what = whats[Math.floor(r() * whats.length)];
        return { ms: NOW - Math.floor(r() * 40 * 86400000) - k, kind: "files", what, text: texts[Math.floor(r() * texts.length)], detail: r() < 0.5 ? "" : "3.2 MB", money: r() < 0.3, path: r() < 0.3 ? "C:\\a" : undefined, ids: r() < 0.4 ? [1, 2] : undefined };
      });
      const days = byDay(list);
      const flat = days.flat();
      if (flat.length !== n) bad.push(`count ${i}`);
      for (let j = 1; j < flat.length; j++) if (flat[j - 1].ms < flat[j].ms) bad.push(`order ${i}`);
      for (const d of days) if (new Set(d.map((x) => new Date(x.ms).toDateString())).size !== 1) bad.push(`day ${i}`);
      if (new Set(days.map((d) => new Date(d[0].ms).toDateString())).size !== days.length) bad.push(`split day ${i}`);
      for (const x of list) {
        const l = actLine("en", x);
        if (!strip(l.main).includes(x.text)) bad.push(`words ${i}`);
        const a = actAction(x);
        const want = x.path ? "open" : x.what === "remembered" && x.ids ? "undo" : x.what === "forgot" && x.ids ? "putback" : null;
        if (a !== want) bad.push(`action ${i}`);
      }
      shapes.add(`${Math.min(n, 6)}-${Math.min(days.length, 6)}-${list.some((x) => x.path) ? 1 : 0}${list.some((x) => x.what === "something_new") ? 1 : 0}`);
    }
    console.log(`activity lines generator: 2,500 cases, ${bad.length} wrong, ${shapes.size} shapes`);
    expect(bad.slice(0, 3)).toEqual([]);
  });
});

describe("every event Rust records has its own line", () => {
  it("found by reading the Rust sources (L: a saved correction was missing at first)", () => {
    const whats = new Set<string>();
    for (const src of [store, lib, chatRs]) {
      for (const m of src.matchAll(/what: "([a-z_]+)"\.into\(\)/g)) whats.add(m[1]);
      for (const m of src.matchAll(/ev\("[a-z]+", "([a-z_]+)"/g)) whats.add(m[1]);
    }
    expect(whats.size).toBeGreaterThan(8);
    for (const w of whats) {
      const l = actLine("en", e(w, "x")).main;
      expect(l, w).not.toBe(actLine("en", e("zzz_unknown", "x")).main);
      expect(l, w).not.toMatch(/\{\w+\}/);
    }
  });
});
