// Connections screen rules (Ali's OK U1–U9): the table (CN2) never shows sending "by itself", and the permissions
// asked follow the state (CN4). 10,000 random rows, plus the five apps as agreed.
import { describe, expect, it } from "vitest";
import { APPS, cells, scopes, type ConnRow, type ConnState } from "../src/connections";

describe("connections", () => {
  it("lists the five apps Ali picked, WhatsApp send only", () => {
    expect(APPS.map((a) => a.code)).toEqual(["AP1", "AP2", "AP3", "AP4", "AP5"]);
    expect(APPS.find((a) => a.id === "whatsapp")!.reads).toBe(false);
    expect(APPS.every((a) => a.licence === "MIT" && (a.version === "" || /^\d+\.\d+\.\d+$/.test(a.version)))).toBe(true);
  });
  it("10,000 rows: sending is never 'on', rights follow the state", () => {
    let s = 20261209;
    const rnd = (k: number) => { s = (s * 16807) % 2147483647; return s % k; };
    const states: ConnState[] = ["off", "reading", "sending"];
    const shapes = new Set<string>();
    for (let i = 0; i < 10_000; i++) {
      const app = APPS[rnd(5)];
      const st = states[rnd(3)];
      const r: ConnRow = { app, state: st, scopes: scopes(app, st), today: { read: rnd(50), sent: [] } };
      const c = cells(r);
      shapes.add(`${app.id} ${st} ${JSON.stringify(c)}`);
      expect(["—", "off", "asks"]).toContain(c.send);
      expect(["—", "off", "asks"]).toContain(c.files);
      expect(r.scopes.some((x) => app.send.includes(x))).toBe(st === "sending");
      if (st === "off") expect([c.read, c.drafts, c.send, c.files, r.scopes.length]).toEqual(["—", "—", "—", "—", 0]);
      if (st !== "off" && app.reads) expect(c.read).toBe("on");
      if (!app.reads) expect(c.read).toBe("—");
    }
    // 5 apps × 3 states: every combination is met (the input has only 15 shapes, said openly)
    expect(shapes.size).toBe(15);
  });
});
