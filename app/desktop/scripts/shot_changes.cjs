// LC5: Settings → Changes, the approved SI-1 example: the plan with its preview (no scripts) and What I understood,
// a red safety change needing two OKs, an "on" change with tests 412/412 ✓ and Back to before. Light/dark, 1280 + 390.
// Usage: npx vite, then SHOT_URL=… SHOT_DIR=… node scripts/shot_changes.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/\s+/g, " ").trim();
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-settings").click();
  await page.setViewportSize({ width, height: 900 });
  const set = page.getByTestId("set-changes");
  await set.scrollIntoViewIfNeeded();
  const st = clean(await set.innerText());
  for (const w of ["Changes to the app", "Make the bookings list show the customer's phone number", "Preview: nothing changed yet", "What I understood",
    "A Phone column after Customer", "Number from the customer card", "Tap to copy", "OK, build it", "Change something",
    "Also ask me before sending a WhatsApp message", "It needs your OK twice.", "Switch it on", "Phone column in Bookings", "tests 412/412 ✓", "Back to before"]) {
    if (!st.includes(w)) fail(`${tag}: changes misses ${w}`);
  }
  const frame = page.getByTestId("ch-preview-c3");
  if ((await frame.getAttribute("sandbox") ?? "x").includes("allow-scripts") || (await frame.getAttribute("sandbox")) === null) fail(`${tag}: preview frame may run scripts`);
  const ft = await page.frameLocator('[data-testid="ch-preview-c3"]').locator("body").innerText();
  for (const w of ["Terex AC 100", "Delta Steel", "+20 100 000 0001", "Liebherr LTM 1050", "Nile Build", "+20 100 000 0002"]) if (!ft.includes(w)) fail(`${tag}: preview misses ${w}`);
  const fh = await page.evaluate(() => { const f = document.querySelector('[data-testid="ch-preview-c3"]'); return [f.clientHeight, f.contentDocument.documentElement.scrollHeight]; });
  if (fh[0] < fh[1]) fail(`${tag}: preview cut off ${fh}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await set.screenshot({ path: `${out}/changes_${tag}.png` });
  // red: one OK is not enough
  await page.getByTestId("ch-on-c2").click();
  if (clean(await page.getByTestId("ch-on-c2").innerText()) !== "Yes, switch it on (second OK)") fail(`${tag}: second OK label`);
  if ((await page.getByTestId("ch-item-c2").getAttribute("data-stage")) !== "tested") fail(`${tag}: red went on after one OK`);
  await page.getByTestId("ch-on-c2").click();
  if ((await page.getByTestId("ch-item-c2").getAttribute("data-stage")) !== "on") fail(`${tag}: red not on after two OKs`);
  // OK, build it → tested; Switch it on → on
  await page.getByTestId("ch-okbuild-c3").click();
  await page.getByTestId("ch-on-c3").waitFor();
  if (!clean(await page.getByTestId("ch-files-c3").innerText()).includes("app/desktop/tests/bookings.test.ts")) fail(`${tag}: files`);
  await page.getByTestId("ch-item-c3").screenshot({ path: `${out}/changes_tested_${tag}.png` });
  await page.getByTestId("ch-on-c3").click();
  await page.getByTestId("ch-back-c3").waitFor();
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "all checks passed");
process.exit(problems ? 1 : 0);
})();
