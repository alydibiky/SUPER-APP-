// Automations (AU-U1–U5, Ali's OK): say it → the rule checked and a dry run with the page's dates (Thu 10 Dec 10:15 →
// Mon 14 Dec 10:15) → saved switched off → on → Run now: board + reminder done, the email asks first → Yes → said
// "not connected yet" (nothing sent) → Undo. Per-automation and Settings "Do everything without asking me" ask twice.
// Delete asks. Light/dark, 1280/390, no sideways scroll.
// Usage: npx vite (port 1420), then node scripts/shot_autos.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/\s+/g, " ").trim();
const sideways = (page) => page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1);
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-autos").click();
  await page.getByTestId("autos").waitFor();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("au-say").fill("when an RFQ email comes from Delta Steel add it to the board, remind me in 2 working days and email Samir");
  await page.getByTestId("au-write").click();
  await page.getByTestId("au-dry").waitFor();
  const dry = clean(await page.getByTestId("au-dry").innerText());
  if (!dry.includes("Thu 10 Dec 2026, 10:15") || !dry.includes("Mon 14 Dec 2026, 10:15") || !dry.includes("asks you first")) fail(`${tag}: dry ${dry}`);
  if (await sideways(page)) fail(`${tag}: dry scrolls sideways`);
  await page.getByTestId("au-dry").screenshot({ path: `${out}/autos_dry_${tag}.png` });
  await page.getByTestId("au-save").click();
  const card = page.locator('[data-testid^="au-card-"]').first();
  await card.waitFor();
  const id = (await card.getAttribute("data-testid")).slice(8);
  if (await page.getByTestId("au-on-" + id).isChecked()) fail(`${tag}: saved switched on`);
  await page.getByTestId("au-on-" + id).check();
  await page.getByTestId("au-run-" + id).click();
  await page.getByTestId("au-runs-" + id).waitFor();
  const runs = clean(await page.getByTestId("au-runs-" + id).innerText());
  if (!runs.includes("✓ Add") || !runs.includes("? Ask you first")) fail(`${tag}: run ${runs}`);
  await page.getByTestId("au-yesstep-3").click();
  await page.waitForFunction(() => /isn't switched on yet/.test(document.querySelector('[data-testid="au-msg"]')?.textContent ?? ""));
  if (await sideways(page)) fail(`${tag}: card scrolls sideways`);
  await card.screenshot({ path: `${out}/autos_card_${tag}.png` });
  await page.locator('[data-testid^="au-undo-"]').first().click();
  await page.waitForFunction(() => /Undid step 2/.test(document.querySelector('[data-testid="au-msg"]')?.textContent ?? ""));
  // AE2: watch a folder
  await page.getByTestId("au-folder").fill("C:\\Users\\Ali\\Downloads");
  await page.getByTestId("au-folder-add").click();
  if (!(await page.getByTestId("au-folders").innerText()).includes("Downloads")) fail(`${tag}: folder not watched`);
  // this automation does everything: asks twice
  await page.getByTestId("au-self-" + id).click(); // it asks first, so it is not ticked yet
  await page.getByTestId("au-twice").waitFor();
  await page.getByTestId("au-yes").click();
  if (!/Are you sure/.test(await page.getByTestId("au-twice").innerText())) fail(`${tag}: not asked twice`);
  await page.getByTestId("au-yes").click();
  await page.getByTestId("au-twice").waitFor({ state: "detached" });
  if (!(await page.getByTestId("au-self-" + id).isChecked())) fail(`${tag}: self not on`);
  // delete asks
  await page.getByTestId("au-del-" + id).click();
  await page.getByTestId("au-delyes").click();
  await card.waitFor({ state: "detached" });
  // Settings → Automations → Do everything without asking me: off at the start, asks twice
  await page.setViewportSize({ width: 1280, height: 900 }); // the sidebar is hidden on a phone width
  await page.getByTestId("feat-settings").click();
  await page.setViewportSize({ width, height: 900 });
  const sec = page.getByTestId("set-autos");
  await sec.scrollIntoViewIfNeeded();
  if (await page.getByTestId("au-all-box").isChecked()) fail(`${tag}: on at the start`);
  await page.getByTestId("au-all-box").click();
  await page.getByTestId("au-yes").click();
  await page.getByTestId("au-yes").click();
  await page.waitForFunction(() => document.querySelector('[data-testid="au-all-box"]')?.checked === true);
  await sec.screenshot({ path: `${out}/autos_settings_${tag}.png` });
  await page.close();
}
await browser.close();
if (problems) { console.error(problems + " problem(s)"); process.exit(1); }
console.log("Automations screenshots OK");
})();
