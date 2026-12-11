// LC6: Files → Library (like Notion): 6 files as rows; Fill with AI fills Project/Crane/Tags (the manual gets its crane);
// change a cell; Board by project; Gallery. Light/dark, 1280/390, no sideways page scroll.
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 2 : 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-files").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("files-tab-library").click();
  await page.getByTestId("fl-table").waitFor();
  if ((await page.getByTestId("fl-row").count()) !== 6) fail(`${tag}: 6 rows`);
  await page.getByTestId("fl-fill").click();
  await page.waitForFunction(() => document.querySelector('[data-testid="fl-msg"]')?.textContent?.startsWith("Filled 6 files"));
  const cranes = await page.getByTestId("fl-crane").evaluateAll((els) => els.map((e) => e.value));
  if (!cranes.includes("Terex AC 100")) fail(`${tag}: crane not filled`);
  await page.getByTestId("fl-project").first().fill("Ahmadi GC-15 (Kuwait)");
  await page.getByTestId("fl-search").click(); // blur saves
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: page scrolls sideways`);
  await page.getByTestId("fl").screenshot({ path: `${out}/files_lib_table_${tag}.png` });
  await page.getByTestId("fl-view-board").click();
  if (!(await page.getByTestId("fl-board").innerText()).includes("Sokhna port")) fail(`${tag}: board`);
  await page.getByTestId("fl").screenshot({ path: `${out}/files_lib_board_${tag}.png` });
  await page.getByTestId("fl-view-gallery").click();
  await page.getByTestId("fl-gallery").waitFor();
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "files library screenshots OK");
process.exit(problems ? 1 : 0);
})();
