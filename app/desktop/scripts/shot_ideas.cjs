// Idea inbox (IB1 + IB2, Ali's OK): save an idea → tags suggested; find it by a tag and by a word typed without the
// Turkish letter; "Make it a task" → date → the task line; delete asks. Light/dark, 1280/390, no sideways scroll.
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/", out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch(); let problems = 0; const fail = (m) => { problems++; console.error(m); };
const sideways = (page) => page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1);
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base); await page.getByTestId("feat-ideas").click(); await page.getByTestId("ideas").waitFor();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("ib-text").fill("Rent a second vinç for the Sokhna job");
  await page.getByTestId("ib-add").click();
  await page.getByTestId("ib-msg").waitFor();
  const first = page.locator('[data-testid^="ib-i"]').first();
  if (!(await first.innerText()).includes("cranes")) fail(`${tag}: no tag suggested`);
  await page.getByTestId("ib-search").fill("vinc");
  if ((await page.locator('[data-testid^="ib-i"]').count()) !== 1) fail(`${tag}: search without ç`);
  await page.getByTestId("ib-search").fill("");
  const id = (await first.getAttribute("data-testid")).slice(3);
  await page.getByTestId("ib-task-" + id).click();
  await page.getByTestId("ib-when").fill("2026-12-13T10:00");
  await page.getByTestId("ib-task-save").click();
  await page.waitForFunction((id) => /Task: 2026-12-13 10:00/.test(document.querySelector(`[data-testid="ib-${id}"]`)?.textContent ?? ""), id);
  if (await sideways(page)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("ideas").screenshot({ path: `${out}/ideas_${tag}.png` });
  await page.getByTestId("ib-del-" + id).click(); await page.getByTestId("ib-delyes").click();
  await page.getByTestId("ib-" + id).waitFor({ state: "detached" });
  await page.close();
}
await browser.close();
if (problems) { console.error(problems + " problem(s)"); process.exit(1); }
console.log("Ideas screenshots OK");
})();
