// Whole home step 1 (Ali's OK): Design → Whole home: the example's 7 rooms add up to 120.00 m²; draw a room with typed
// lengths (3000 → 2000 → 3000 → close) → 6.00 m² more = 126.00; a door on a wall; click → its panel; Undo; Delete
// asks. Light/dark, 1280/390, no sideways scroll.
// Usage: npx vite (port 1420), then node scripts/shot_home.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/\s+/g, " ").trim();
const sideways = (page) => page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1);
// a point on the plan, in mm → a click on the screen (the plan's viewBox can change after each step)
const clickMm = (page, x, y, move = false) => page.evaluate(([x, y, move]) => {
  const s = document.querySelector('[data-testid="hm-plan"]'); const vb = s.viewBox.baseVal; const r = s.getBoundingClientRect();
  const cx = r.left + ((x - vb.x) / vb.width) * r.width, cy = r.top + ((y - vb.y) / vb.height) * r.height;
  for (const t of move ? ["mousemove"] : ["mousemove", "click"]) s.dispatchEvent(new MouseEvent(t, { clientX: cx, clientY: cy, bubbles: true }));
}, [x, y, move]);
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-design").click();
  await page.getByTestId("st-mode-home").click();
  await page.getByTestId("home").waitFor();
  await page.setViewportSize({ width, height: 900 });
  if (clean(await page.getByTestId("hm-total").innerText()) !== "120.00 m²") fail(`${tag}: total`);
  if ((await page.locator('[data-testid^="hm-room-"]').count()) !== 7) fail(`${tag}: not 7 rooms`);
  if (await page.getByTestId("hm-problems").count()) fail(`${tag}: example has problems`);
  if (await sideways(page)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("home").screenshot({ path: `${out}/home_plan_${tag}.png` });
  // a new room by typed lengths, next to the flat
  await page.getByTestId("hm-tool-room").click();
  await clickMm(page, 12000, 0);
  await clickMm(page, 14000, 0, true); await page.getByTestId("hm-len").fill("3000"); await page.getByTestId("hm-len").press("Enter");
  await clickMm(page, 15000, 1500, true); await page.getByTestId("hm-len").fill("2000"); await page.getByTestId("hm-len").press("Enter");
  await clickMm(page, 13000, 2000, true); await page.getByTestId("hm-len").fill("3000"); await page.getByTestId("hm-len").press("Enter");
  await clickMm(page, 12000, 0); // close on the first corner
  await page.waitForFunction(() => document.querySelector('[data-testid="hm-total"]')?.textContent?.includes("126.00"));
  if (!(await page.getByTestId("hm-props").count())) fail(`${tag}: new room not picked`);
  // a door on the living room's wall
  await page.getByTestId("hm-tool-door").click();
  await clickMm(page, 5300, 0); // past the window (1,000–4,500)
  await page.getByTestId("hm-props").waitFor();
  if ((await page.getByTestId("hm-o-w").inputValue()) !== "800") fail(`${tag}: door width`);
  await page.getByTestId("hm-o-w").fill("2000");
  await page.waitForFunction(() => /door_width/.test(document.querySelector('[data-testid="hm-problems"]')?.textContent ?? ""));
  await page.getByTestId("hm-undo").click();
  if (await page.getByTestId("hm-problems").count()) fail(`${tag}: undo didn't fix it`);
  await page.getByTestId("hm-del").click();
  await page.getByTestId("hm-delyes").click();
  await page.getByTestId("hm-tool-select").click();
  await page.locator('[data-testid="hm-room-r6"] polygon').click({ force: true });
  if (clean(await page.getByTestId("hm-props").innerText()).indexOf("20.00 m²") < 0) fail(`${tag}: bedroom 2 area`);
  if (await sideways(page)) fail(`${tag}: scrolls sideways after drawing`);
  await page.getByTestId("home").screenshot({ path: `${out}/home_edit_${tag}.png` });
  await page.close();
}
await browser.close();
if (problems) { console.error(problems + " problem(s)"); process.exit(1); }
console.log("Whole home screenshots OK");
})();
