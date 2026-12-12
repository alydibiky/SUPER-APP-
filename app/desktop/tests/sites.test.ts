// Settings → Sites (LC1): the plain lines, the reasons, and the preview's buttons (the same shapes the laptop returns).
import { describe, expect, it } from "vitest";
import { STRINGS } from "../src/i18n";
import { sitesAdd, sitesForgetPassword, sitesSavePassword, sitesView } from "../src/sites";
import { siteError, siteLine, watchLine } from "../src/sitesText";

const base = { id: "x", host: "parts.example.com", url: "https://parts.example.com/", name: "P", added_ms: 0, signed_in_ms: null, password_ms: null, watch: null, last_check_ms: 0, last_status: "" };

describe("sites text", () => {
  it("says how each site signs in, with Egypt's date", () => {
    expect(siteLine("en", { ...base, password_ms: Date.UTC(2026, 11, 9, 7) })).toBe("password saved · you asked, 9 Dec");
    expect(siteLine("en", { ...base, signed_in_ms: Date.UTC(2026, 10, 29, 23) })).toBe("signed in by you · 30 Nov"); // 01:00 in Cairo
    expect(siteLine("en", base)).toBe("not signed in yet · press Open and sign in");
    expect(watchLine("en", { ...base, watch: 540 })).toBe("Checked every day at 09:00 (Egypt time)");
    expect(watchLine("en", base)).toBe("Not checked by the assistant");
  });
  it("turns every engine reason into words", () => {
    for (const k of ["not_encrypted", "not_a_safe_https_address", "too_many", "bad_time", "bad_password", "open_the_site_first", "no_saved_password_for_this_site"]) {
      expect(siteError("en", "Error: " + k)).not.toContain("_");
    }
  });
  it("has every new line in English (Arabic later)", () => {
    const keys = Object.keys(STRINGS.en).filter((k) => k.startsWith("sites."));
    expect(keys.length).toBeGreaterThan(30);
    for (const k of keys) expect((STRINGS.en as Record<string, string>)[k].trim()).not.toBe("");
  });
});

describe("sites preview", () => {
  it("adds https sites only, saves and forgets a password", async () => {
    await expect(sitesAdd("http://parts.example.com", "", null)).rejects.toThrow("not_encrypted");
    await expect(sitesAdd("not an address", "", null)).rejects.toThrow("not_a_safe_https_address");
    const v = await sitesAdd("Orders.Example.com/x", "Orders", 600);
    const s = v.sites.find((x) => x.host === "orders.example.com")!;
    expect(s.name).toBe("Orders");
    expect(s.watch).toBe(600);
    await expect(sitesSavePassword(s.id, "u", "")).rejects.toThrow("bad_password");
    expect((await sitesSavePassword(s.id, "u", "p")).sites.find((x) => x.id === s.id)!.password_ms).toBeGreaterThan(0);
    expect((await sitesForgetPassword(s.id)).sites.find((x) => x.id === s.id)!.password_ms).toBeNull();
    expect((await sitesView()).sites.length).toBe(3);
  });
});
