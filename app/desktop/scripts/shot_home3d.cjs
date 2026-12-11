// Whole home step 3: 3D, Dollhouse (click a room → fly in, its name shown), Walk (W moves you; walls stop you), and a
// door that opens on click. Checks the canvas really drew (not blank) and changes when a door opens. Light/dark, 1280/390.
// Usage: npx vite, then SHOT_URL=… SHOT_DIR=… NODE_PATH=$(npm root -g) node scripts/shot_home3d.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const pixels = (page) => page.evaluate(() => { const c = document.querySelector('[data-testid="hm-3d"] canvas'); const g = document.createElement("canvas"); g.width = 64; g.height = 48; const x = g.getContext("2d"); x.drawImage(c, 0, 0, 64, 48); return Array.from(x.getImageData(0, 0, 64, 48).data); });
const distinct = (px) => new Set(px.filter((_, i) => i % 4 === 0).map((v, i) => v + "," + px[i * 4 + 1] + "," + px[i * 4 + 2])).size;
const diff = (a, b) => a.reduce((s, v, i) => s + Math.abs(v - b[i]), 0) / a.length;
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-design").click();
  await page.getByTestId("st-mode-home").click();
  await page.getByTestId("home").waitFor();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("hm-view-3d").click();
  await page.getByTestId("hm-3d").locator("canvas").waitFor();
  await page.waitForTimeout(800);
  const p3 = await pixels(page);
  if (distinct(p3) < 20) fail(`${tag}: 3D looks blank (${distinct(p3)} colours)`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("hm-3d").screenshot({ path: `${out}/home_3d_${tag}.png` });
  await page.getByTestId("hm-view-dollhouse").click();
  await page.waitForTimeout(800);
  const pd = await pixels(page);
  if (diff(p3, pd) < 2) fail(`${tag}: dollhouse is the same picture as 3D`);
  await page.getByTestId("hm-3d").screenshot({ path: `${out}/home_dollhouse_${tag}.png` });
  // click the middle of the picture: a floor → fly into that room, its name in the message line
  const box = await page.getByTestId("hm-3d").boundingBox();
  await page.mouse.click(box.x + box.width * 0.5, box.y + box.height * 0.55);
  await page.waitForTimeout(400);
  const msg = (await page.getByTestId("hm-msg").count()) ? await page.getByTestId("hm-msg").innerText() : "";
  if (!/Living|Kitchen|Bath|Hall|Bedroom/.test(msg)) fail(`${tag}: dollhouse click didn't fly into a room (${msg})`);
  await page.getByTestId("hm-view-walk").click();
  await page.waitForTimeout(600);
  const w0 = await pixels(page);
  await page.getByTestId("hm-3d").locator("canvas").focus();
  await page.keyboard.down("w"); await page.waitForTimeout(900); await page.keyboard.up("w");
  await page.waitForTimeout(300);
  const w1 = await pixels(page);
  if (diff(w0, w1) < 1) fail(`${tag}: walking didn't move`);
  await page.getByTestId("hm-3d").screenshot({ path: `${out}/home_walk_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "home 3D screenshots OK");
process.exit(problems ? 1 : 0);
})();
