// Settings → Attune link (AT-U1…AT-U6), light and dark, 1280 and 390. Checks: the paired phone with Remove; public
// users off; rules Tasks (5) by themselves, Budgets (1) and Receipts (3) ask; the first ask card "1 of 4" with the
// photo staying unless ticked; the budget card adds up (6,200 + 4,100 = 10,300 · 1,700 left); the stop switch.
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
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base + "?phoneway=wifi"); // the example's paired phone
  await page.getByTestId("feat-settings").click();
  const sec = page.getByTestId("set-attune");
  await sec.waitFor();
  await page.setViewportSize({ width, height: 900 });
  await page.waitForTimeout(500);
  await sec.scrollIntoViewIfNeeded();
  const s = clean(await sec.innerText());
  for (const want of ["Attune on Ali's Honor 🔒 paired link Remove", "Public users off", "Tasks (5)", "Budgets (1)", "Receipts (3)", "Send to Attune? 1 of 4", "Receipt “Safety shoes ×4” · 2,370 EGP → Site materials", "The photo stays on the laptop"])
    if (!s.includes(want)) fail(`${tag}: missing ${want}`);
  if ((await page.getByTestId("at-rule-tasks").inputValue()) !== "by_themselves" || (await page.getByTestId("at-rule-receipts").inputValue()) !== "ask") fail(`${tag}: rules`);
  if (await page.getByTestId("at-device").count() < 1) fail(`${tag}: no paired device shown`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await sec.screenshot({ path: `${out}/attune_link_${tag}.png` });
  await page.getByTestId("at-photo").check();
  if (clean(await sec.innerText()).includes("The photo stays on the laptop")) fail(`${tag}: photo line after tick`);
  for (let k = 0; k < 3; k++) await page.getByTestId("at-send").click();
  const b = clean(await page.getByTestId("at-budget").innerText());
  if (!b.includes("Spent before 6,200") || !b.includes("Spent now · left 10,300 · 1,700")) fail(`${tag}: budget ${b}`);
  await page.getByTestId("at-budget").scrollIntoViewIfNeeded();
  await sec.screenshot({ path: `${out}/attune_budget_${tag}.png` });
  await page.getByTestId("at-on").uncheck();
  await page.getByTestId("at-stopped").waitFor();
  await page.getByTestId("at-send").click();
  if (!clean(await sec.innerText()).includes("The link is stopped. Turn it on first.")) fail(`${tag}: stopped send`);
  if (width === 1280) await sec.screenshot({ path: `${out}/attune_stopped_${scheme}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problems` : "attune: all checks pass");
process.exit(problems ? 1 : 0);
})();
