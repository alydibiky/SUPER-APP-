// Whole home step 4 (HR1): click Bedroom 2 → Render this room → a Quick render traces to the end (or Stop keeps what
// is there) → Save picture. Checks the picture is not blank. Light/dark at 1280 (rendering is slow without a GPU here).
// Usage: npx vite, then SHOT_URL=… SHOT_DIR=… NODE_PATH=$(npm root -g) node scripts/shot_home_render.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_1280`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-design").click();
  await page.getByTestId("st-mode-home").click();
  await page.getByTestId("hm-room-r6").click({ position: { x: 5, y: 5 } }).catch(() => {});
  await page.locator('[data-testid="hm-rooms"] tr', { hasText: "Bedroom 2" }).click();
  await page.getByTestId("hm-render-room").click();
  await page.getByTestId("hm-render").waitFor();
  // let it trace a while, then Stop (keeps what is traced) — a full Quick render without a GPU takes minutes here
  await page.waitForTimeout(25000);
  await page.evaluate(() => document.querySelector('[data-testid="hm-r-stop"]')?.click());
  await page.getByTestId("hm-r-go").waitFor({ timeout: 120000 });
  const note = await page.getByTestId("hm-r-note").innerText();
  if (!/passes of light|Stopped at/.test(note)) fail(`${tag}: note ${note}`);
  const colours = await page.evaluate(() => { const c = document.querySelector('[data-testid="hm-r-canvas"]'); const g = document.createElement("canvas"); g.width = 64; g.height = 40; const x = g.getContext("2d"); x.drawImage(c, 0, 0, 64, 40); const d = x.getImageData(0, 0, 64, 40).data; const s = new Set(); for (let i = 0; i < d.length; i += 4) s.add((d[i] >> 3) + "," + (d[i + 1] >> 3) + "," + (d[i + 2] >> 3)); return s.size; });
  if (colours < 15) fail(`${tag}: the render looks blank (${colours} colours)`);
  if (await page.getByTestId("hm-r-save").isDisabled()) fail(`${tag}: can't save`);
  await page.getByTestId("hm-render").screenshot({ path: `${out}/home_render_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "home render screenshots OK");
process.exit(problems ? 1 : 0);
})();
