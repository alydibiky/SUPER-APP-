// Settings → Phone link (U1, U3, U4): the preview flow follows the same rules as the app — nothing paired
// without Allow, Refuse pairs nothing, an answer for a phone that stopped asking is refused, Remove forgets.
import { describe, expect, it, vi } from "vitest";
import { phoneAnswer, phoneOn, phonePair, phoneRemove, phoneView, previewQr, whenText } from "../src/phone";

describe("phone link preview", () => {
  it("off → on → pair → asks → Refuse pairs nothing → Allow pairs → Remove", async () => {
    vi.useFakeTimers();
    expect((await phoneView()).on).toBe(false);
    let v = await phoneOn(true);
    expect(v.on && v.ready).toBe(true);
    v = await phonePair();
    expect(v.pair?.code).toBe("482 913");
    expect(v.pair?.code_left).toBeLessThanOrEqual(60);
    expect(v.asking).toBeNull();
    vi.advanceTimersByTime(1600);
    v = await phoneView();
    expect(v.asking?.emojis.map((e) => e.e).join(" ")).toBe("🐪 ⚓ 🌙 🔑");
    const id = v.asking!.id;
    await expect(phoneAnswer("someone-else", true)).rejects.toBe("gone");
    v = await phoneAnswer(id, false);
    expect(v.devices).toHaveLength(0);
    await phonePair();
    vi.advanceTimersByTime(1600);
    v = await phoneAnswer(id, true);
    expect(v.devices.map((d) => d.name)).toEqual(["Ali's Honor"]);
    expect(v.pair).toBeNull();
    v = await phoneRemove(id);
    expect(v.devices).toHaveLength(0);
    v = await phoneOn(false);
    expect(v.on).toBe(false);
    vi.useRealTimers();
  });

  it("the preview QR has its three corner squares and is drawn on white", () => {
    const s = previewQr();
    expect(s.startsWith("<svg")).toBe(true);
    expect(s).toContain('fill="#fff"');
    expect(s.match(/<rect /g)!.length).toBeGreaterThan(100);
  });

  it("dates read plainly", () => {
    const now = new Date(2026, 11, 8, 18, 0).getTime();
    expect(whenText(new Date(2026, 11, 8, 17, 20).getTime(), now)).toBe("today 17:20");
    expect(whenText(new Date(2026, 11, 6, 9, 5).getTime(), now)).toBe("6 Dec, 09:05");
    expect(whenText(new Date(2025, 0, 2, 9, 5).getTime(), now)).toBe("2 Jan 2025, 09:05");
  });
});

// One chat on the laptop and the phone (Ali, 2026-12-08): a turn the phone adds shows on the laptop.
import { listChats, onChatsChanged, openChat, previewPhoneTurn, sendChat } from "../src/chat";
describe("one chat on both", () => {
  it("the phone continues a laptop chat: the laptop is told, and the chat holds both turns in order", async () => {
    vi.useRealTimers();
    await sendChat("كام الساعة دلوقتي؟");
    const [row] = await listChats("");
    const told: string[] = [];
    const off = await onChatsChanged((id) => told.push(id));
    previewPhoneTurn(row.id, "and in Cairo?", "Same time: Egypt is one zone.");
    expect(told).toEqual([row.id]);
    const c = await openChat(row.id);
    expect(c.turns.map((t) => t.user)).toEqual(["كام الساعة دلوقتي؟", "and in Cairo?"]);
    expect((await listChats(""))[0].turns).toBe(2);
    off();
    previewPhoneTurn(row.id, "x", "y");
    expect(told.length).toBe(1);
  });
});

// ---------- U4: the status bar says which way (Wi-Fi / away direct / tunnel) ----------
import { barKey } from "../src/phone";
import { t as tr } from "../src/i18n";

describe("phone status bar (U4)", () => {
  const rng = (seed: number) => () => { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return (seed >>> 0) / 2 ** 32; };
  const run = (seed: number, n: number) => {
    const r = rng(seed);
    const routes = ["home", "direct", "tunnel", "Home", " tunnel", "relay", "", "wifi", "TUNNEL", "home‏", "مباشر"];
    const names = ["Ali's Honor", "هاتف علي", "  Site phone ", "📱 2", "A {name} B", "x".repeat(40)];
    let wrong = 0;
    const shapes = new Set<string>();
    for (let i = 0; i < n; i++) {
      const route = routes[Math.floor(r() * routes.length)];
      const name = names[Math.floor(r() * names.length)];
      const k = barKey(route);
      const want = ({ home: "🏠 Wi-Fi", direct: "🌍 Away · direct", tunnel: "🌍 Away · tunnel" } as Record<string, string>)[route] ?? null;
      shapes.add(route + "|" + name.length);
      if (want === null) { if (k !== null) wrong++; continue; }
      const line = tr("en", k!, { name });
      if (line !== `📱 ${name} · ${want}`) wrong++;
    }
    return { wrong, shapes: shapes.size };
  };
  it("10,000 routes and names: exact words, unknown ways show nothing", () => {
    const { wrong, shapes } = run(20261209, 10_000);
    expect(wrong).toBe(0);
    expect(shapes).toBe(66); // every route × name-length shape is covered (the input has only 66)
  });
  it("held-out seed", () => expect(run(424243, 10_000).wrong).toBe(0));
});
