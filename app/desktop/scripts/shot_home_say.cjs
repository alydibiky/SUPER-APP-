// Whole home step 6: "Say it" (3-bedroom flat 12 × 10 m → 7 rooms, 120.00 m², checked by code) and "Trace a picture"
// (a plan picture under the drawing; two clicks + 4500 → the scale is set; the walls tool is next). Light/dark, 1280/390.
// Usage: npx vite, then SHOT_URL=… SHOT_DIR=… NODE_PATH=$(npm root -g) node scripts/shot_home_say.cjs
const { chromium } = require("playwright");
const path = require("path");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const pic = path.resolve(__dirname, "../../../docs/img/home_drawing_plan.png");
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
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
  await page.getByTestId("hm-say").fill("3-bedroom flat 12 × 10 m with a big kitchen");
  await page.getByTestId("hm-say-go").click();
  await page.waitForFunction(() => /A plan with 7 rooms, 120.00 m²/.test(document.querySelector('[data-testid="hm-msg"]')?.textContent ?? ""), null, { timeout: 10000 });
  if ((await page.getByTestId("hm-total").innerText()).replace(/\s+/g, " ").trim() !== "120.00 m²") fail(`${tag}: total`);
  if ((await page.locator('[data-testid^="hm-open-d"]').count()) !== 6) fail(`${tag}: 6 doors`);
  if (await page.getByTestId("hm-problems").count()) fail(`${tag}: problems after say it`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("home").screenshot({ path: `${out}/home_say_${tag}.png` });
  // trace: open the picture, click two points 4,000 mm apart on screen (at the first scale), type their real length
  await page.getByTestId("hm-trace-file").setInputFiles(pic);
  await page.getByTestId("hm-bg").waitFor();
  await clickMm(page, 1000, 1000);
  await clickMm(page, 5000, 1000);
  await page.getByTestId("hm-scale").waitFor();
  await page.getByTestId("hm-scale-len").fill("4500");
  await page.getByTestId("hm-scale-set").click();
  const msg = await page.getByTestId("hm-msg").innerText();
  if (!/Scale set \(\d+\.\d\d mm per pixel\)/.test(msg)) fail(`${tag}: scale ${msg}`);
  if ((await page.getByTestId("hm-tool-wall").getAttribute("aria-checked")) !== "true") fail(`${tag}: wall tool next`);
  await page.getByTestId("home").screenshot({ path: `${out}/home_trace_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "home say/trace screenshots OK");
process.exit(problems ? 1 : 0);
})();
