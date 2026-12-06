// Designed decks (DS1 + DS5, Ali's OK 2026-12-06): "Make a PowerPoint about our fleet for Al-Sayer" → try 1 had a
// wall of text (the design check caught it on the saved file, the AI redesigned) → card with "✓ Design check
// 100/100 · Nile gold", what was fixed, and the "Design" fold opened. English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_deck.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "");
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}${width === 390 ? "_390" : ""}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.goto(base);
  await page.getByTestId("type-box").fill("Make a PowerPoint about our crane fleet for Al-Sayer Group");
  await page.getByTestId("type-box").press("Enter");
  await page.setViewportSize({ width, height: 900 });
  // DS3b: every deck starts with the three looks; this script picks Nile gold
  await page.getByTestId("looks-card").locator("figure", { hasText: "Nile gold" }).getByRole("button", { name: "Use this" }).click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const turn = clean(await page.locator(".turn").last().innerText());
  if (!turn.includes("Design check 81/100 with 2 things to fix: the AI is redesigning (try 1 of 3)")) fail(`${tag}: try 1 line: ${turn}`);
  const card = page.getByTestId("file-card").last();
  if (clean(await card.getByTestId("file-name").innerText()) !== "Fleet Al-Sayer.pptx") fail(`${tag}: name`);
  const dl = clean(await card.getByTestId("file-design").innerText());
  if (dl !== "✓ Design check 100/100 · Nile gold") fail(`${tag}: design line: ${dl}`);
  const fx = clean(await card.getByTestId("file-fixed").innerText());
  if (!fx.startsWith("✎ Fixed before showing you: slide 2: 9 bullets (this layout shows 8)")) fail(`${tag}: fixed: ${fx}`);
  await card.getByTestId("file-brief").locator("summary").click();
  const brief = clean(await card.getByTestId("file-brief").innerText());
  for (const w of ["Nile gold · heavy, trustworthy", "Fonts: Segoe UI Semibold, Segoe UI", "Drawing: mobile", "Slides: title → big → chart → process → three → table → compare → closing"]) if (!brief.includes(w)) fail(`${tag}: brief misses ${w}: ${brief}`);
  if ((await card.locator(".swatches i").count()) !== 4) fail(`${tag}: swatches`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/deck_card_${tag}.png` });
  else await page.screenshot({ path: `${out}/deck_card_phone_${scheme}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "deck screenshots OK");
process.exit(problems ? 1 : 0);
})();
