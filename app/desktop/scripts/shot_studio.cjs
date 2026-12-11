// Design studio (DS-U1–U7, Ali's OK 2026-12-10): the plan from above + the 3D view; "say it" → the layout (preview
// answer) is checked and drawn; pick a unit → its sizes; Materials → a walnut front; Cut → the totals add up;
// Sheets → each sheet drawn; Export → the file name. Light/dark, 1280/390, no sideways scroll.
// Materials: tiles with pictures, the sample board, say it, Add material (refused then added), delete asks first.
// Render: angle + Quick, Stop keeps the picture, Save picture; once, Compare two doors and Keep one.
// Usage: npx vite (port 1420), then node scripts/shot_studio.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] });
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/\s+/g, " ").trim();
const sideways = (page) => page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1);
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); localStorage.removeItem("sa_pv_studio"); localStorage.removeItem("sa_pv_studio_materials"); } catch {} }, scheme);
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
  // materials (RM1–RM3): real tiles, the sample board, say it → picked tiles → Use these
  await page.getByTestId("st-tab-materials").click();
  await page.getByTestId("st-mat-walnut18").click();
  if ((await page.getByTestId("st-mat-walnut18").getAttribute("aria-checked")) !== "true") fail(`${tag}: walnut not picked`);
  const imgs = await page.evaluate(() => [...document.querySelectorAll(".st-tile img")].filter((i) => !i.complete || !i.naturalWidth || !i.src.startsWith("data:image/")).length);
  if (imgs) fail(`${tag}: ${imgs} tiles without a picture`);
  if (!(await page.getByTestId("st-board").count())) fail(`${tag}: no sample board`);
  await page.getByTestId("st-msay").fill("oak doors please");
  await page.getByTestId("st-mask").click();
  await page.getByTestId("st-pick").waitFor();
  await page.getByTestId("st-use").click();
  // Add material: a wrong thickness is refused with words, then a right one joins the library as "yours"
  await page.getByTestId("st-add-mat-front").click();
  await page.getByTestId("st-f-name").fill("Ash veneer");
  await page.getByTestId("st-f-t").fill("60");
  await page.getByTestId("st-f-save").click();
  if (!clean(await page.getByTestId("st-f-problems").innerText()).includes("thickness_3_50")) fail(`${tag}: 60 mm accepted`);
  await page.getByTestId("st-f-t").fill("18");
  await page.getByTestId("st-f-save").click();
  await page.getByTestId("st-mat-own-ash-veneer").waitFor();
  if (!clean(await page.getByTestId("st-mat-own-ash-veneer").innerText()).includes("yours")) fail(`${tag}: own tile not marked`);
  if (await sideways(page)) fail(`${tag}: materials scroll sideways`);
  await page.getByTestId("st-msay").scrollIntoViewIfNeeded();
  await page.evaluate(() => document.querySelector('[data-testid="st-msay"]')?.scrollIntoView({ block: "start" }));
  await page.screenshot({ path: `${out}/studio_materials_${tag}.png` }); // what is on screen (a tall element paints only its visible part)
  // deleting asks first (it is not used yet, so it may go)
  await page.getByTestId("st-del-own-ash-veneer").click();
  await page.getByTestId("st-delask").waitFor();
  await page.getByTestId("st-delyes").click();
  await page.getByTestId("st-mat-own-ash-veneer").waitFor({ state: "detached" });
  // render (RR1, RR3): pick the angle and Quick, start, stop early, save the picture
  await page.getByTestId("st-tab-render").click();
  await page.getByTestId("st-angle-island").click();
  await page.getByTestId("st-q-quick").click();
  await page.getByTestId("st-go").click();
  await page.waitForFunction(() => /[1-9]\d* %/.test(document.querySelector('[data-testid="st-prog"]')?.textContent ?? ""), null, { timeout: 120000 });
  await page.getByTestId("st-stop").click();
  await page.getByTestId("st-savepic").waitFor({ timeout: 120000 });
  const rnote = clean(await page.getByTestId("st-rnote").innerText());
  if (!/Stopped at/.test(rnote)) fail(`${tag}: render note ${rnote}`);
  await page.getByTestId("st-savepic").click();
  await page.waitForFunction(() => /\.png/.test(document.querySelector('[data-testid="st-msg"]')?.textContent ?? ""));
  if (await sideways(page)) fail(`${tag}: render tab scrolls sideways`);
  await page.evaluate(() => document.querySelector('[data-testid="st-renderpanel"]')?.scrollIntoView({ block: "start" }));
  await page.screenshot({ path: `${out}/studio_render_${tag}.png` });
  if (tag === "light_1280") { // RR2 once: two doors side by side, then keep one
    await page.getByTestId("st-cmp-oak18").check();
    await page.getByTestId("st-cmp-walnut18").check();
    await page.getByTestId("st-cmpgo").click();
    await page.getByTestId("st-keep-walnut18").waitFor({ timeout: 600000 });
    await page.getByTestId("st-keep-walnut18").click();
    if (!/walnut/i.test(await page.getByTestId("st-msg").innerText())) fail(`${tag}: keep didn't say`);
    await page.getByTestId("st-cmp").screenshot({ path: `${out}/studio_compare_${tag}.png` });
  }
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
