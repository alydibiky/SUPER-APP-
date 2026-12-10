// Support helper (Ali's IN2 + AS2 + DS1), light and dark, 1280 and 390. Checks: the board's columns hold
// 11 · 11 · 14 (+ 4 folded) = 40; on the phone one column at a time by the chips; an "always you" card can't be
// moved to Answered (no such choice); a draft asks Send · Edit · Don't send; the 08:00 card adds up to 40.
// Run with `npx vite --port 1431` and SHOT_URL=http://localhost:1431/.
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
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); localStorage.removeItem("sa_sup_morning_hidden"); } catch {} }, scheme);
  // the 08:00 card: a fixed morning clock (09:41) so it shows
  await page.clock.install({ time: new Date(2026, 11, 10, 9, 41) });
  await page.goto(base);
  await page.setViewportSize({ width, height: 900 });
  const am = page.getByTestId("sup-morning");
  await am.waitFor();
  const amt = clean(await am.innerText());
  if (!amt.includes("14 + 11 + 9 + 2 + 4 = 40") || !amt.includes("Still waiting: 22")) fail(`${tag}: morning ${amt}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: home scrolls sideways`);
  await am.screenshot({ path: `${out}/support_morning_${tag}.png` });
  await page.getByTestId("sup-am-open").click();
  const scr = page.getByTestId("support-screen");
  await scr.waitFor();
  await page.waitForTimeout(400);
  const cols = {};
  for (const c of ["needs_you", "drafts", "answered"]) cols[c] = await page.getByTestId(`sup-col-${c}`).locator(".sup-card").count();
  if (cols.needs_you !== 11 || cols.drafts !== 11 || cols.answered !== 14) fail(`${tag}: columns ${JSON.stringify(cols)}`);
  if (!clean(await page.getByTestId("sup-noreply").innerText()).includes("No reply needed (4) · 11 + 11 + 14 + 4 = 40")) fail(`${tag}: no reply line`);
  const opts = await page.getByTestId("sup-move-p0").locator("option").allInnerTexts();
  if (opts.includes("Answered") || opts.includes("No reply needed")) fail(`${tag}: always-you can move to ${opts}`);
  const visible = [];
  for (const c of ["needs_you", "drafts", "answered"]) if (await page.getByTestId(`sup-col-${c}`).isVisible()) visible.push(c);
  if (width === 390 ? visible.join() !== "needs_you" : visible.length !== 3) fail(`${tag}: visible columns ${visible}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: board scrolls sideways`);
  await page.locator(".page").first().evaluate((e) => e.scrollTo(0, 0));
  await page.screenshot({ path: `${out}/support_board_${tag}.png` });
  if (width === 390) {
    await page.getByTestId("sup-chip-drafts").click();
    if (!(await page.getByTestId("sup-col-drafts").isVisible()) || (await page.getByTestId("sup-col-needs_you").isVisible())) fail(`${tag}: chip didn't switch`);
    const d = clean(await page.getByTestId("sup-card-p11").innerText());
    if (!d.includes("Send") || !d.includes("Don't send")) fail(`${tag}: draft card ${d}`);
    await page.screenshot({ path: `${out}/support_drafts_${tag}.png` });
  } else {
    // drag Mona's "always you" card onto Answered: refused with the reason, card stays
    await page.getByTestId("sup-card-p0").dragTo(page.getByTestId("sup-col-answered"));
    const note = clean(await page.getByTestId("sup-note").innerText());
    if (!note.startsWith("“Always you” stays with you")) fail(`${tag}: drag note ${note}`);
    if ((await page.getByTestId("sup-col-needs_you").locator(".sup-card").count()) !== 11) fail(`${tag}: always card moved`);
    // drag a draft to Answered (allowed: nothing sent)
    await page.getByTestId("sup-card-p12").dragTo(page.getByTestId("sup-col-answered"));
    if ((await page.getByTestId("sup-col-answered").locator(".sup-card").count()) !== 15) fail(`${tag}: draft not moved`);
    await page.getByTestId("sup-answers").scrollIntoViewIfNeeded();
    await page.getByTestId("sup-answers").screenshot({ path: `${out}/support_answers_${tag}.png` });
  }
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problems` : "support: all checks pass");
process.exit(problems ? 1 : 0);
})();
