// Whole home step 2 (HE3): the example's furniture (bed, wardrobe, desk in Bedroom 2; sofa + TV unit in the living
// room) with no problems; one cutting list for the home (parts, sheets, edge tape, hardware; the sofa listed as
// bought); add a bookcase by clicking in a room → its panel; push it into a wall → shown in red with the words;
// Turn 90°; Undo. Light/dark, 1280/390, no sideways scroll.
// Usage: npx vite, then SHOT_URL=… SHOT_DIR=… NODE_PATH=$(npm root -g) node scripts/shot_home_furniture.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/\s+/g, " ").trim();
const clickMm = (page, x, y) => page.evaluate(([x, y]) => {
  const s = document.querySelector('[data-testid="hm-plan"]'); const vb = s.viewBox.baseVal; const r = s.getBoundingClientRect();
  const cx = r.left + ((x - vb.x) / vb.width) * r.width, cy = r.top + ((y - vb.y) / vb.height) * r.height;
  for (const t of ["mousemove", "click"]) s.dispatchEvent(new MouseEvent(t, { clientX: cx, clientY: cy, bubbles: true }));
}, [x, y]);
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 2 : 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-design").click();
  await page.getByTestId("st-mode-home").click();
  await page.getByTestId("home").waitFor();
  await page.setViewportSize({ width, height: 900 });
  if (await page.getByTestId("hm-problems").count()) fail(`${tag}: the example has problems: ${await page.getByTestId("hm-problems").innerText()}`);
  if ((await page.locator('[data-testid^="hm-furn-"]').count()) !== 5) fail(`${tag}: 5 pieces`);
  const cut = clean(await page.getByTestId("hm-cut").innerText());
  if (!cut.includes("Cutting list for the whole home") || !cut.includes("Sofa: 2200 × 900 × 850 mm")) fail(`${tag}: cut ${cut}`);
  if (!clean(await page.getByTestId("hm-hw").innerText()).startsWith("Hardware: 20 hinges")) fail(`${tag}: hinges`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("hm-plan").screenshot({ path: `${out}/home_furniture_${tag}.png` });
  await page.getByTestId("hm-cut").screenshot({ path: `${out}/home_cut_${tag}.png` });
  // add a bookcase in Bedroom 1 (0..4500 × 5000..10000)
  await page.getByTestId("hm-tool-furniture").click();
  await page.getByTestId("hm-fkind").selectOption("bookcase");
  await clickMm(page, 1000, 9600);
  await page.getByTestId("hm-props").waitFor();
  if ((await page.getByTestId("hm-fname").inputValue()) !== "Bookcase") fail(`${tag}: new piece name`);
  // 800 × 300 at (1000, 9600) → reaches 9900 < 9925: fine; move it to y = 9700 → into the wall
  if (await page.getByTestId("hm-problems").count()) fail(`${tag}: bookcase placed fine but problems`);
  await page.getByTestId("hm-f-y").fill("9700");
  const pr = clean(await page.getByTestId("hm-problems").innerText());
  if (!/into_wall_/.test(pr)) fail(`${tag}: into wall not shown: ${pr}`);
  if (!(await page.locator('[data-testid^="hm-furn-"] rect.bad').count())) fail(`${tag}: not red`);
  await page.getByTestId("hm-props").screenshot({ path: `${out}/home_furn_props_${tag}.png` });
  await page.getByTestId("hm-undo").click();
  if (await page.getByTestId("hm-problems").count()) fail(`${tag}: undo didn't put it back`);
  await page.getByTestId("hm-f-turn").click();
  if (!(await page.getByTestId("hm-f-turn").innerText()).includes("90°")) fail(`${tag}: turn`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "home furniture screenshots OK");
process.exit(problems ? 1 : 0);
})();
