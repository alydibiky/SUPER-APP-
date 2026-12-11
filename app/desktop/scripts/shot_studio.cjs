// Design studio (DS-U1–U7, Ali's OK 2026-12-10): the plan from above + the 3D view; "say it" → the layout (preview
// answer) is checked and drawn; pick a unit → its sizes; Materials → a walnut front; Cut → the totals add up;
// Sheets → each sheet drawn; Export → the file name. Light/dark, 1280/390, no sideways scroll.
// Usage: npx vite (port 1420), then node scripts/shot_studio.cjs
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
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); localStorage.removeItem("sa_pv_studio"); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-design").click();
  await page.getByTestId("studio").waitFor();
  await page.setViewportSize({ width, height: 900 });
  await page.waitForTimeout(800);
  // the agreed example: wall A is full, wall B has 2400 − 560 − 1800 = 40 mm free
  const fit = clean(await page.getByTestId("st-fit").innerText());
  if (!fit.includes("0") || !fit.includes("40")) fail(`${tag}: free line ${fit}`);
  if (await page.getByTestId("st-problems").count()) fail(`${tag}: the example has problems`);
  if ((await page.locator('[data-testid^="st-plan-"]').count()) < 8) fail(`${tag}: plan units missing`);
  if (!(await page.getByTestId("st-3d").count())) fail(`${tag}: no 3D view`);
  if (await sideways(page)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("studio").screenshot({ path: `${out}/studio_${tag}.png` });
  // say it
  await page.getByTestId("st-say").fill("L kitchen 3.2 by 2.4 m with an island, oak fronts");
  await page.getByTestId("st-ask").click();
  await page.getByTestId("st-msg").waitFor();
  const said = clean(await page.getByTestId("st-msg").innerText());
  if (!/checked/i.test(said)) fail(`${tag}: say-it message ${said}`);
  // pick a unit on the plan → its sizes
  await page.locator('[data-testid^="st-plan-"]').first().click();
  await page.getByTestId("st-edit").waitFor();
  if ((await page.getByTestId("st-edit-w").inputValue()) === "") fail(`${tag}: no width`);
  // materials: one unit gets walnut
  await page.getByTestId("st-tab-materials").click();
  await page.getByTestId("st-mat-walnut18").click();
  if ((await page.getByTestId("st-mat-walnut18").getAttribute("aria-checked")) !== "true") fail(`${tag}: walnut not picked`);
  await page.getByTestId("st-mats").screenshot({ path: `${out}/studio_materials_${tag}.png` });
  // cut list: the parts in the rows add up to the total
  await page.getByTestId("st-tab-cut").click();
  const sums = await page.evaluate(() => {
    const rows = [...document.querySelectorAll(".st-tbl tbody tr")].map((r) => +r.children[1].textContent);
    return { rows: rows.reduce((a, b) => a + b, 0), total: +document.querySelector(".st-tbl tfoot tr").children[1].textContent };
  });
  if (!sums.total || sums.rows !== sums.total) fail(`${tag}: parts ${sums.rows} ≠ total ${sums.total}`);
  const cut = clean(await page.getByTestId("st-cut").innerText());
  if (!/hinges/i.test(cut) || !/sheet/i.test(cut)) fail(`${tag}: cut tab ${cut.slice(0, 200)}`);
  if (await sideways(page)) fail(`${tag}: cut tab scrolls sideways`);
  await page.getByTestId("st-cut").screenshot({ path: `${out}/studio_cut_${tag}.png` });
  await page.getByTestId("st-export").click();
  await page.waitForFunction(() => /\.csv/.test(document.querySelector('[data-testid="st-msg"]')?.textContent ?? ""));
  // sheets
  await page.getByTestId("st-tab-sheets").click();
  if ((await page.getByTestId("st-sheet").count()) < 1) fail(`${tag}: no sheets drawn`);
  await page.getByTestId("st-sheet").first().screenshot({ path: `${out}/studio_sheet_${tag}.png` });
  if (await sideways(page)) fail(`${tag}: sheets scroll sideways`);
  await page.close();
}
await browser.close();
if (problems) { console.error(problems + " problem(s)"); process.exit(1); }
console.log("Design studio screenshots OK");
})();
