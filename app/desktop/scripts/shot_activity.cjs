// "What happened" + Backups (A-U1–U5, Ali's OK 2026-12-06): the sidebar entry, the list by day with Ali's
// examples, filter chips (Money, Memory), search, Undo, Back up now, Restore → the ask.
// English, light + dark, 1280 + 390. Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_activity.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "");
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}${width === 390 ? "_390" : ""}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.goto(base);
  await page.getByTestId("feat-activity").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("activity").waitFor();
  const all = clean(await page.getByTestId("act-list").innerText());
  for (const w of ["Made Quote Al-Sayer.xlsx", "5 formulas ✓ · Total 9,834.23 · you tapped Looks right", "Remembered LTM 1100 · Kuwait · day rate 1,200 KWD", "Switched to the model jais-3"]) if (!all.includes(w)) fail(`${tag}: missing "${w}"`);
  if ((await page.locator(".actday").count()) !== 2) fail(`${tag}: day groups ${await page.locator(".actday").count()}`);
  const last = clean(await page.getByTestId("backup-last").innerText());
  if (!last.includes("12 chats, 37 facts, 4 skills, your templates · 3.2 MB")) fail(`${tag}: backup last: ${last}`);
  if (width === 1280) await page.getByTestId("activity").screenshot({ path: `${out}/activity_${tag}.png` });
  // filters
  await page.getByTestId("act-f-money").click();
  if ((await page.locator(".actrow").count()) !== 2) fail(`${tag}: money filter ${await page.locator(".actrow").count()}`);
  await page.getByTestId("act-f-memory").click();
  if ((await page.locator(".actrow").count()) !== 2) fail(`${tag}: memory filter`);
  if (width === 1280) await page.getByTestId("activity").screenshot({ path: `${out}/activity_memory_${tag}.png` });
  await page.getByTestId("act-f-all").click();
  await page.getByTestId("act-search").fill("kwd");
  if ((await page.locator(".actrow").count()) !== 2) fail(`${tag}: search kwd ${await page.locator(".actrow").count()}`);
  await page.getByTestId("act-search").fill("nothing like this");
  await page.getByTestId("act-none").waitFor();
  await page.getByTestId("act-search").fill("");
  // Undo a remembered fact
  await page.getByTestId("act-do-undo").first().click();
  await page.getByText("moved to the Memory trash").first().waitFor({ timeout: 5000 }).catch(() => fail(`${tag}: undo line`));
  // Back up now, Restore asks
  await page.getByTestId("backup-now").click();
  await page.getByTestId("backup-ok").waitFor();
  await page.getByTestId("backup-restore").click();
  await page.getByTestId("backup-list").waitFor();
  await page.locator("[data-testid=backup-list] button").nth(2).click();
  const ask = clean(await page.getByTestId("backup-ask").innerText());
  if (!/^Restore the backup of (yesterday|4 Dec) 09:15\?/.test(ask)) fail(`${tag}: ask: ${ask}`);
  if (width === 1280) await page.getByTestId("backups").screenshot({ path: `${out}/activity_restore_${tag}.png` });
  await page.getByTestId("backup-ask-yes").click();
  await page.getByTestId("backup-ok").waitFor();
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`);
  if (width === 390) await page.screenshot({ path: `${out}/activity_phone_${scheme}.png`, fullPage: true });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "Activity screenshots OK");
process.exit(problems ? 1 : 0);
})();
