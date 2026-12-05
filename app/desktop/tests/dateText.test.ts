// Hijri date card + Settings → Dates wording (Ali's OK 2026-12-05, U1–U7): numbers, Arabic digits, right order.
import { describe, expect, it } from "vitest";
import HIJRI_RS from "../../tools/src/hijri.rs?raw";
import { fullCard } from "../src/chat";
import { STRINGS } from "../src/i18n";
import { alsoMoves, dateBig, dateCopy, dateSub, daysText, differsLine, fixError, gregText, hijriText, holidayLines, monthsList, parseIso, shiftDay, sitesLine, whyLaptop, workingMinus, workingRange } from "../src/dateText";

const HOL_2027 = [
  ["2027-01-07", "coptic_christmas", "fixed"], ["2027-01-25", "jan25", "fixed"], ["2027-03-09", "fitr", "moon"], ["2027-03-10", "fitr", "moon"],
  ["2027-03-11", "fitr", "moon"], ["2027-04-25", "sinai", "fixed"], ["2027-05-01", "labour", "fixed"], ["2027-05-03", "sham", "easter"],
  ["2027-05-15", "arafat", "moon"], ["2027-05-16", "adha", "moon"], ["2027-05-17", "adha", "moon"], ["2027-05-18", "adha", "moon"],
  ["2027-06-06", "new_year", "moon"], ["2027-06-30", "jun30", "fixed"], ["2027-07-23", "jul23", "fixed"], ["2027-08-14", "mawlid", "moon"],
  ["2027-10-06", "armed_forces", "fixed"],
].map(([date, code, kind]) => ({ date, code, kind }));

describe("dates in words", () => {
  it("Hijri and Gregorian dates, both languages", () => {
    expect(hijriText("en", [1448, 6, 24])).toBe("24 Jumada al-Akhirah 1448 AH");
    expect(hijriText("ar", [1448, 6, 24])).toBe("٢٤ جمادى الآخرة ١٤٤٨ هـ");
    expect(gregText("en", "2026-12-05")).toBe("Saturday 5 Dec 2026");
    expect(gregText("ar", "2026-12-05")).toBe("السبت ٥ ديسمبر ٢٠٢٦");
    expect(gregText("en", "2027-02-08")).toBe("Monday 8 Feb 2027");
    expect(gregText("en", "2027-02-30")).toBe(""); // never a guessed date
    expect(hijriText("en", [1448, 13, 1])).toBe("");
    expect(shiftDay("2026-11-30", 1)).toBe("2026-12-01");
    expect(shiftDay("2027-03-01", -1)).toBe("2027-02-28");
  });
  it("weekdays match the real calendar for 3,000 random days (1900–2200)", () => {
    const en = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
    let seed = 7;
    for (let k = 0; k < 3000; k++) {
      seed = (seed * 1103515245 + 12345) % 2147483648;
      const d = new Date(Date.UTC(1900, 0, 1) + (seed % 109572) * 86400000);
      const iso = d.toISOString().slice(0, 10);
      expect(gregText("en", iso).split(" ")[0], iso).toBe(en[d.getUTCDay()]);
      expect(parseIso(iso), iso).not.toBeNull();
    }
  });
  it("days from today", () => {
    expect(daysText("en", 65)).toBe("65 days from today");
    expect(daysText("ar", 65)).toBe("بعد ٦٥ يوم من النهارده");
    expect([daysText("en", 0), daysText("en", 1), daysText("en", -1), daysText("en", -3)]).toEqual(["today", "tomorrow", "yesterday", "3 days ago"]);
    expect(daysText("en", null)).toBe("");
  });
});

describe("the today card (U1)", () => {
  const web = fullCard({ kind: "today", greg: "2026-12-05", hijri: [1448, 6, 24], calc: "uq", source: "web", sites: ["dar-alifta.org", "ahram.org.eg"], laptop: [1448, 6, 25],
    fix: [6, 5, 4, 7].map((m) => ({ year: 1448, month: m, offset: 1 })) });
  it("from the web: Egypt's date, two sites, what the Saudi table says, and the months the button moves", () => {
    expect(dateBig("en", web)).toBe("24 Jumada al-Akhirah 1448 AH");
    expect(dateSub("en", web)).toBe("Saturday 5 Dec 2026 · in Egypt");
    expect(sitesLine("en", web)).toBe("✓✓ two sites agree");
    expect(sitesLine("ar", web)).toBe("✓✓ موقعين متفقين");
    expect(differsLine("en", web)).toBe("The Saudi table (Umm al-Qura) says 25 Jumada al-Akhirah 1448 AH.");
    expect(differsLine("ar", web)).toBe("الجدول السعودي (أم القرى) بيقول ٢٥ جمادى الآخرة ١٤٤٨ هـ.");
    expect(alsoMoves("en", web.fix)).toBe("This also moves Jumada al-Ula 1448, Rabi al-Akhir 1448 and Rajab 1448 by 1 day, so every month stays 29 or 30 days.");
    expect(alsoMoves("ar", web.fix)).toBe("ده كمان بيحرّك جمادى الأولى ١٤٤٨، ربيع الآخر ١٤٤٨ ورجب ١٤٤٨ يوم، عشان كل شهر يفضل ٢٩ أو ٣٠ يوم.");
    expect(alsoMoves("en", web.fix.slice(0, 1))).toBe("");
    expect(dateCopy("en", web)).toBe("24 Jumada al-Akhirah 1448 AH · Saturday 5 Dec 2026 · in Egypt");
  });
  it("on the laptop: says why", () => {
    const lap = fullCard({ kind: "today", greg: "2026-12-05", hijri: [1448, 6, 25], calc: "uq", source: "laptop", why: "offline" });
    expect(dateSub("en", lap)).toBe("Saturday 5 Dec 2026 · Umm al-Qura · computed by code");
    expect(whyLaptop("en", "offline")).toBe("No internet now, so computed on this laptop.");
    expect(whyLaptop("ar", "not_sure")).toContain("المواقع");
    expect(whyLaptop("en", "")).toBe("");
  });
  it("errors from Rust in words", () => {
    expect(fixError("en", "length:1448:8:31")).toBe("Not possible: Shaban 1448 would be 31 days (a month is 29 or 30), and you set that month yourself.");
    expect(fixError("ar", "length:1448:8:31")).toContain("شعبان ١٤٤٨");
    expect(fixError("en", "offset")).toBe("Only 1 day earlier, the same day, or 1 day later.");
    expect(fixError("en", "anything")).toBe("That month can't be changed.");
    expect(monthsList("en", [{ year: 1448, month: 9, offset: 1 }])).toBe("Ramadan 1448");
  });
});

describe("other cards (U2, U4, U5)", () => {
  it("1 Ramadan 1448 and Eid al-Fitr", () => {
    const r = fullCard({ kind: "to_greg", greg: "2027-02-08", hijri: [1448, 9, 1], calc: "uq", expected: true, days_from_today: 65 });
    expect(dateBig("en", r)).toBe("Monday 8 Feb 2027");
    expect(dateSub("en", r)).toBe("1 Ramadan 1448 AH · 65 days from today · Umm al-Qura");
    const e = fullCard({ kind: "when", greg: "2027-03-09", last: "2027-03-11", hijri: [1448, 10, 1], calc: "uq", expected: true, days_from_today: 94, event: "fitr" });
    expect(dateBig("ar", e)).toBe("التلات ٩ مارس ٢٠٢٧");
    expect(dateSub("en", e)).toBe("Eid al-Fitr · 1 Shawwal 1448 AH · to Thursday 11 Mar 2027 · 94 days from today · Umm al-Qura");
  });
  it("Egypt's holidays 2027: 17 days in 13 rows, several days in a row are one row", () => {
    const rows = holidayLines("en", HOL_2027);
    expect(rows.length).toBe(13);
    expect(rows.reduce((n, r) => n + r.dates.length, 0)).toBe(17);
    expect(rows[2]).toMatchObject({ day: "9–11 Mar", weekday: "Tuesday–Thursday", name: "Eid al-Fitr", kind: "moon" });
    expect(rows[5]).toMatchObject({ day: "3 May", weekday: "Monday", name: "Sham el-Nessim", kind: "easter" });
    expect(holidayLines("ar", HOL_2027)[2].day).toBe("٩–١١ مارس");
    // Arafat (15 May) and Eid al-Adha (16–18 May) are next to each other but different holidays: two rows
    expect(rows.filter((r) => r.name === "Arafat Day" || r.name === "Eid al-Adha").map((r) => r.dates.length)).toEqual([1, 3]);
  });
  it("working days in March 2027: 20, or 23 without holidays", () => {
    const w = fullCard({ kind: "working", calc: "uq", expected: true, holidays: HOL_2027.filter((h) => h.code === "fitr"), count: 20, without: 23, from: "2027-03-01", to: "2027-03-31" });
    expect(dateBig("en", w)).toBe("20 working days");
    expect(workingRange("en", w)).toBe("1 Mar – 31 Mar 2027 · weekend Friday + Saturday (8 days)");
    expect(workingMinus("en", w)).toBe("minus Eid al-Fitr 9, 10, 11 Mar · 23 − 3 = 20");
    expect(workingMinus("ar", w)).toBe("ناقص عيد الفطر ٩ و١٠ و١١ مارس · ٢٣ − ٣ = ٢٠");
    // the numbers on the card add up: without − skipped = with
    expect((w.without ?? 0) - w.holidays.length).toBe(w.count);
  });
});

describe("the screen knows every name the engine uses", () => {
  const rs: string = HIJRI_RS;
  it("every holiday code has English and Arabic", () => {
    const codes = [...rs.matchAll(/"([a-z_0-9]+)",\s*\n?\s*"[A-Z]/g)].map((m) => m[1]).concat("sham");
    expect(codes.length).toBeGreaterThanOrEqual(13);
    for (const c of codes) {
      expect(STRINGS.en[`hol.${c}` as keyof typeof STRINGS.en], c).toBeTruthy();
      expect(STRINGS.ar[`hol.${c}` as keyof typeof STRINGS.ar], c).toBeTruthy();
    }
  });
  it("month names match the engine's", () => {
    const block = rs.slice(rs.indexOf("pub const MONTHS"), rs.indexOf("];", rs.indexOf("pub const MONTHS")));
    const pairs = [...block.matchAll(/\("([^"]+)", "([^"]+)"\)/g)].map((m) => [m[1], m[2]]);
    expect(pairs.length).toBe(12);
    pairs.forEach(([en, ar], i) => {
      expect(hijriText("en", [1448, i + 1, 1])).toBe(`1 ${en} 1448 AH`);
      expect(hijriText("ar", [1448, i + 1, 1])).toBe(`١ ${ar} ١٤٤٨ هـ`);
    });
  });
});

// ---- generator: 10,000 random cards (+ held-out seeds); a 2,500 sample on every run ----
function rng(seed: number) { let s = seed >>> 0 || 1; return (n: number) => { s ^= s << 13; s >>>= 0; s ^= s >> 17; s ^= s << 5; s >>>= 0; return s % n; }; }
const KINDS = ["today", "to_greg", "to_hijri", "when", "holidays", "working"];
const CODES = ["coptic_christmas", "jan25", "sinai", "labour", "jun30", "jul23", "armed_forces", "sham", "new_year", "mawlid", "fitr", "arafat", "adha"];
function card(seed: number) {
  const r = rng(seed);
  const iso = (n: number) => new Date(Date.UTC(1900, 0, 1) + n * 86400000).toISOString().slice(0, 10);
  const day0 = r(109000);
  const greg = iso(day0);
  const hijri: [number, number, number] = [1300 + r(300), 1 + r(12), 1 + r(30)];
  const kind = KINDS[r(KINDS.length)];
  const n = 1 + r(20);
  const hol = Array.from({ length: n }, (_, k) => ({ date: iso(day0 + k + r(2) * 3 * k), code: CODES[r(CODES.length)], kind: ["fixed", "moon", "easter", "announced"][r(4)] }))
    .sort((a, b) => a.date.localeCompare(b.date)).filter((h, k, a) => k === 0 || a[k - 1].date !== h.date);
  const skipped = r(4);
  return fullCard({ kind, greg, last: r(3) === 0 ? iso(day0 + 1 + r(3)) : null, hijri, calc: r(2) ? "uq" : "tab", expected: !!r(2), announced: !!r(2),
    days_from_today: r(4000) - 2000, event: r(2) ? CODES[r(CODES.length)] : `month:${1 + r(12)}`, year: 1900 + r(300), holidays: hol,
    count: 20 - skipped, without: 20, from: greg, to: iso(day0 + 30), source: r(2) ? "web" : "laptop", why: ["offline", "not_sure", "no_web"][r(3)],
    sites: ["dar-alifta.org", "ahram.org.eg", "masrawy.com"].slice(0, 2 + r(2)), laptop: r(2) ? hijri : null,
    fix: Array.from({ length: 1 + r(4) }, () => ({ year: hijri[0], month: 1 + r(12), offset: r(2) ? 1 : -1 })) });
}
function check(seed: number): string | null {
  const c = card(seed);
  const shape = new Set<string>();
  for (const lang of ["en", "ar"] as const) {
    const lines = [dateBig(lang, c), dateSub(lang, c), differsLine(lang, c), alsoMoves(lang, c.fix), sitesLine(lang, c), whyLaptop(lang, c.why ?? ""),
      c.kind === "working" ? workingRange(lang, c) + workingMinus(lang, c) : "", ...holidayLines(lang, c.holidays).flatMap((l) => [l.day, l.weekday, l.name])];
    for (const l of lines) {
      if (/\{\w+\}/.test(l)) return `seed ${seed} ${lang}: placeholder left in "${l}"`;
      if (lang === "ar" && /[0-9]/.test(l.replace(/<[^>]*>/g, ""))) return `seed ${seed}: Western digit in Arabic "${l}"`;
      if (/undefined|NaN|null/.test(l)) return `seed ${seed} ${lang}: "${l}"`;
    }
    if (!dateBig(lang, c)) return `seed ${seed} ${lang}: empty big line for ${c.kind}`;
    const merged = holidayLines(lang, c.holidays);
    if (merged.reduce((n, x) => n + x.dates.length, 0) !== c.holidays.length) return `seed ${seed}: a holiday day was lost when merging`;
    shape.add(c.kind + merged.length);
  }
  const wd = new Date(c.greg + "T00:00:00Z").getUTCDay();
  if (gregText("en", c.greg).split(" ")[0] !== ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"][wd]) return `seed ${seed}: wrong weekday for ${c.greg}`;
  if (!hijriText("en", c.hijri).startsWith(`${c.hijri![2]} `)) return `seed ${seed}: Hijri day lost`;
  return null;
}
const runGen = (from: number, n: number) => { const fails: string[] = []; for (let s = from; s < from + n; s++) { const e = check(s); if (e && fails.length < 5) fails.push(e); else if (e) fails.push(""); } return fails; };

describe("date card generator", () => {
  it("2,500 random cards on every run", () => {
    const start = 1 + (Math.floor(Date.now() / 1000) % 1000) * 2500;
    const f = runGen(start, 2500);
    expect(f.slice(0, 5), `seeds ${start}.. failed ${f.length}`).toEqual([]);
  });
  it.skipIf(!import.meta.env.FULL)("main 10,000 and held-out 10,000 (FULL=1)", () => {
    const a = runGen(1, 10000), b = runGen(900001, 10000);
    console.log(`date cards: main ${10000 - a.length}/10000, held-out ${10000 - b.length}/10000`);
    expect([a.slice(0, 5), b.slice(0, 5)]).toEqual([[], []]);
  });
});
