// JS3 (Ali's OK U1–U7): the Jais-ASR download card in the Transcriber (asks first), a note's label and "Written by",
// and Settings → Speech ("Always use Qwen3-ASR"). Light and dark, 1280 and 390. Run with `npx vite` (SHOT_URL).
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
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); localStorage.removeItem("tr_jais_later"); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-transcriber").click();
  await page.getByTestId("tr-jais").waitFor();
  await page.setViewportSize({ width, height: 900 });
  await page.waitForTimeout(500);
  const card = clean(await page.getByTestId("tr-jais").innerText());
  if (!card.includes("Download Jais-ASR for Arabic voice notes?") || !card.includes("6.3 GB (Apache-2.0)") || !card.includes("Until it is here, Qwen3-ASR writes every note")) fail(`${tag}: card ${card}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("tr-jais").screenshot({ path: `${out}/js3_jais_card_${tag}.png` });
  // the list shows the label; the open note says which model wrote it
  const list = clean(await page.locator("[data-testid=transcriber]").innerText());
  if (!list.includes("Egyptian Arabic")) fail(`${tag}: no label in the list`);
  await page.getByText("Site call 07-12").first().click();
  await page.getByTestId("tr-written-by").waitFor();
  const by = clean(await page.getByTestId("tr-written-by").innerText());
  if (by !== "Written by Jais-ASR Q8_0 (Arabic) · Egyptian Arabic") fail(`${tag}: ${by}`);
  if (width === 1280) await page.locator("[data-testid=transcriber]").screenshot({ path: `${out}/js3_note_${scheme}.png` });
  // Not now hides the card
  await page.getByTestId("tr-jais-no").click();
  if (await page.getByTestId("tr-jais").count()) fail(`${tag}: Not now didn't hide the card`);
  // Settings → Speech (from the home screen, like the other Settings checks)
  // (2026-12-12 fix of this script, not the app: at phone width the side bar is folded away, so the Settings button is
  // pressed at desktop width and the page is then shown at the shot's width, as in the other shot scripts)
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(base);
  await page.getByTestId("feat-settings").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("set-speech").waitFor();
  const box = page.getByTestId("sp-always-qwen");
  if (await box.isChecked()) fail(`${tag}: Always use Qwen3-ASR starts on`);
  await box.check();
  if (!(await box.isChecked())) fail(`${tag}: switch`);
  await page.getByTestId("set-speech").screenshot({ path: `${out}/js3_settings_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problems` : "js3: all checks pass");
process.exit(problems ? 1 : 0);
})();
