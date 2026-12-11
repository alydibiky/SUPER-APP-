// Food (FO1–FO3, Ali's OK): Plan my week → days with kcal/protein (from the table) → shopping list; a price per kg
// → that row's EGP and the total (money only for priced foods); Today: "2 eggs and a loaf" → 375 kcal · 20.3 g;
// Fridge: a photo → foods seen → dishes. Light/dark, 1280/390, no sideways scroll.
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/", out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch(); let problems = 0; const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/\s+/g, " ").trim();
const sideways = (page) => page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1);
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base); await page.getByTestId("feat-food").click(); await page.getByTestId("food").waitFor();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("fo-say").fill("high protein, cheap breakfasts");
  await page.getByTestId("fo-plan").click();
  await page.getByTestId("fo-week").waitFor();
  // Sat: ful 200 (220) + pita 90 (247.5) + egg 50 (77.5) + chicken 150 (247.5) + rice 200 (260) + tomato 100 (18) + feta 60 (158.4) + pita 90 (247.5) + banana 120 (106.8) = 1,583.2 → 1,583
  if (!clean(await page.getByTestId("fo-week").innerText()).includes("1,583 kcal")) fail(`${tag}: day total`);
  await page.getByTestId("fo-price-egg").fill("80"); await page.getByTestId("fo-price-egg").blur();
  await page.waitForFunction(() => document.querySelector('[data-testid="fo-egp"]')?.textContent?.trim() === "8.00"); // 100 g × 80 EGP/kg
  if (await sideways(page)) fail(`${tag}: plan scrolls sideways`);
  await page.getByTestId("food").screenshot({ path: `${out}/food_plan_${tag}.png` });
  await page.getByTestId("fo-tab-today").click();
  await page.getByTestId("fo-meal").fill("2 eggs and a loaf of bread"); await page.getByTestId("fo-log").click();
  await page.waitForFunction(() => /Today 375 \/ 2,200 kcal · protein 20.3 \/ 100 g/.test(document.querySelector('[data-testid="fo-today"]')?.textContent ?? ""));
  await page.getByTestId("fo-today").screenshot({ path: `${out}/food_today_${tag}.png` });
  await page.getByTestId("fo-tab-fridge").click();
  await page.getByTestId("fo-photo").setInputFiles({ name: "fridge.jpg", mimeType: "image/jpeg", buffer: Buffer.from([0xff, 0xd8, 0xff, 0xe0]) });
  await page.getByTestId("fo-dishes").waitFor();
  if (!clean(await page.getByTestId("fo-seen").innerText()).includes("Egg, boiled")) fail(`${tag}: fridge foods`);
  if (await sideways(page)) fail(`${tag}: fridge scrolls sideways`);
  await page.close();
}
await browser.close();
if (problems) { console.error(problems + " problem(s)"); process.exit(1); }
console.log("Food screenshots OK");
})();
