// GG2 (Gmail guide): the pasted-keys check is the same as Rust's (gmail_desk::check_client, same cases in
// src-tauri/tests/gmail_desk.rs), the preview walks the 6 steps, an unknown error never crashes the screen,
// and every guide line has English words (EN first).
import { describe, expect, it } from "vitest";
import { clientProblem, currentStep, gmailConnect, gmailSaveClient, gmailTick, gmailView, resetGmailPreview, STEPS } from "../src/gmail";
import { errText } from "../src/GmailGuide";
import { STRINGS, type Key } from "../src/i18n";

describe("Gmail guide", () => {
  it("checks the pasted keys like Rust does", () => {
    expect(clientProblem(" 1234-abc.apps.googleusercontent.com ", " GOCSPX-abc_DEF ")).toBe("");
    expect(clientProblem("1234-abc", "s")).toBe("client_id_looks_wrong");
    expect(clientProblem("x y.apps.googleusercontent.com", "s")).toBe("client_id_looks_wrong");
    expect(clientProblem("1-a.apps.googleusercontent.com", "")).toBe("secret_looks_wrong");
    expect(clientProblem("1-a.apps.googleusercontent.com", "has space")).toBe("secret_looks_wrong");
  });
  it("walks the 6 steps, then connects reading only", async () => {
    resetGmailPreview();
    let v = await gmailView();
    expect(currentStep(v)).toBe(0);
    for (let i = 0; i < 5; i++) await gmailTick(i, true);
    v = await gmailView();
    expect(currentStep(v)).toBe(5);
    await expect(gmailConnect(false)).rejects.toBe("gmail_client_missing");
    await expect(gmailSaveClient("bad", "x")).rejects.toBe("client_id_looks_wrong");
    await gmailSaveClient("1-a.apps.googleusercontent.com", "GOCSPX-x");
    v = await gmailView();
    expect(v.client_saved && v.steps.every(Boolean)).toBe(true);
    expect(await gmailConnect(false)).toBe("reading");
  });
  it("an error it doesn't know is shown as given, never a crash", () => {
    expect(errText("en", "google:access_denied")).toBe(STRINGS.en["gm.err.google" as Key]);
    expect(errText("en", "Error: sign_in_timed_out")).toContain("5 minutes");
    expect(errText("en", "something_new")).toBe("something_new");
  });
  it("every step has its title and words", () => {
    for (let i = 1; i <= STEPS; i++) for (const p of ["t", "d"]) expect(STRINGS.en[`gm.s${i}.${p}` as Key]?.length).toBeGreaterThan(5);
  });
});
