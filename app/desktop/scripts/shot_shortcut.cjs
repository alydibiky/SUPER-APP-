// Ali's K1 + Q1 (OK S1–S9): the small ask box (its own 600 × 440 window) and Settings → Shortcuts, light and dark.
// Checks: the example answer (14 t ÷ 17.5 t = 80 %), the footer keys, Esc / Enter, Change… with pressed keys, a
// refused change (Ctrl+Space: Excel uses it), Turn off / on, and the "keys taken" note. Run with `npx vite` on 1420.
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/\s+/g, " ").trim();
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`); };
for (const scheme of ["light", "dark"]) {
  const page = await browser.newPage({ viewport: { width: 600, height: 440 }, deviceScaleFactor: 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base + "?ask=example");
  await page.getByTestId("askbox").waitFor();
  const outText = clean(await page.getByTestId("askbox-out").innerText());
  if (!outText.includes("الإجمالي 14 طن (12.5 + 0.9 + 0.6). 14 ÷ 17.5 = 80٪ من الجدول.")) fail(`${scheme}: answer ${outText}`);
  const ft = clean(await page.locator(".askbox-ft").innerText());
  if (!ft.includes("Enter: ask · Esc: hide · Ctrl+Alt+Space again: hide") || !ft.includes("Open in the app")) fail(`${scheme}: footer ${ft}`);
  if (await page.getByTestId("askbox-open").isDisabled()) fail(`${scheme}: Open in the app is off`);
  await sideways(page, scheme + " ask");
  await page.screenshot({ path: `${out}/askbox_answer_${scheme}.png` });
  // empty box, just opened
  await page.goto(base + "?ask");
  await page.getByTestId("askbox").waitFor();
  if (await page.getByTestId("askbox-out").count()) fail(`${scheme}: empty box shows an answer`);
  if (!(await page.getByTestId("askbox-open").isDisabled())) fail(`${scheme}: Open in the app before a question`);
  if (await page.evaluate(() => document.activeElement?.getAttribute("data-testid")) !== "askbox-in") fail(`${scheme}: not ready to type`);
  await page.screenshot({ path: `${out}/askbox_empty_${scheme}.png` });
  // Enter with nothing typed asks nothing
  await page.getByTestId("askbox-in").press("Enter");
  if (await page.getByTestId("askbox-out").count()) fail(`${scheme}: empty question was asked`);
  await page.close();
}
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  for (const q of ["", "?shortcut=taken"]) {
    const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme });
    page.on("pageerror", (e) => fail("page error: " + e.message));
    await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
    await page.goto(base + q);
    await page.getByTestId("feat-settings").click();
    await page.getByTestId("set-shortcut").waitFor();
    await page.setViewportSize({ width, height: 900 });
    await page.waitForTimeout(600); // the cards fade in
    const sec = page.getByTestId("set-shortcut");
    const st = clean(await page.getByTestId("sc-state").innerText());
    if (q) {
      if (!st.startsWith("⚠ Ctrl+Alt+Space is already used by another program")) fail(`${tag}: taken: ${st}`);
      if (!(await page.getByTestId("sc-retry").count())) fail(`${tag}: no Try again`);
      await sideways(page, tag + " taken");
      await sec.screenshot({ path: `${out}/shortcut_taken_${tag}.png` });
      await page.close();
      continue;
    }
    if (st !== "✓ Working: free on this laptop") fail(`${tag}: state ${st}`);
    await sideways(page, tag + " settings");
    await sec.screenshot({ path: `${out}/shortcut_settings_${tag}.png` });
    // Change…: Ctrl+Space is refused (Excel), Ctrl+Alt+K is used
    await page.getByTestId("sc-change").click();
    await page.getByTestId("sc-press").press("Control+Space");
    await page.getByTestId("sc-use").click();
    const err = clean(await page.getByTestId("sc-err").innerText());
    if (!err.startsWith("Most programs use Ctrl+Space")) fail(`${tag}: refusal ${err}`);
    await page.getByTestId("sc-press").press("Control+Alt+KeyK");
    if (!clean(await page.getByTestId("sc-press").innerText()).startsWith("Use Ctrl+Alt+K?")) fail(`${tag}: pressed keys`);
    if (width === 1280) await sec.screenshot({ path: `${out}/shortcut_change_${scheme}.png` });
    await page.getByTestId("sc-use").click();
    if (clean(await page.getByTestId("sc-note").innerText()) !== "Saved: Ctrl+Alt+K") fail(`${tag}: saved note`);
    // Turn off and on
    await page.getByTestId("sc-onoff").click();
    if (!clean(await page.getByTestId("sc-state").innerText()).startsWith("Off.")) fail(`${tag}: off`);
    await page.getByTestId("sc-onoff").click();
    if (!clean(await page.getByTestId("sc-state").innerText()).startsWith("✓ Working")) fail(`${tag}: on again`);
    await page.close();
  }
}
await browser.close();
console.log(problems ? `${problems} problems` : "shortcut screens: all checks pass");
process.exit(problems ? 1 : 0);
})();
