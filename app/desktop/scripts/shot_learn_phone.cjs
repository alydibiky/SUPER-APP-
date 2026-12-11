// LP1 (Ali's OK 2026-12-11): Learn on the phone. The morning card "📚 Turkish: 17 cards today (5 new + 12 review)",
// Start → a card → tap to see the answer → Again/Hard/Good/Easy with their times (from the laptop's FSRS) → the next
// card → all done. Preview stand-ins. English, light + dark, 390 px (and 1280 to check it stays one column).
// Usage: npm run dev, then SHOT_URL=… SHOT_DIR=… NODE_PATH=$(npm root -g) node scripts/shot_learn_phone.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const width of [390, 1280]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width, height: 844 }, deviceScaleFactor: width === 390 ? 2 : 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base + "?phone");
  await page.getByTestId("mb-learn").waitFor();
  const m = await page.getByTestId("mb-learn").innerText();
  if (!m.includes("Turkish: 17 cards today (5 new + 12 review)")) fail(`${tag}: morning card ${m}`);
  if (!m.includes("4 days in a row")) fail(`${tag}: streak`);
  await page.getByTestId("mb-learn").scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/learn_phone_morning_${tag}.png` });
  await page.getByTestId("mb-learn-start").click();
  const face = await page.getByTestId("mb-learn-card").innerText();
  if (!face.includes("vinç") || face.includes("crane") || !face.includes("Tap to see the answer") || !face.includes("3 left")) fail(`${tag}: front ${face}`);
  if ((await page.getByTestId("mb-learn-good").count()) !== 0) fail(`${tag}: buttons before the answer`);
  await page.getByTestId("mb-learn-flip").click();
  const want = { again: "Again1 min", hard: "Hard5½ min", good: "Good10 min", easy: "Easy8 days" };
  for (const [r, w] of Object.entries(want)) { const x = (await page.getByTestId("mb-learn-" + r).innerText()).replace(/\s+/g, ""); if (x !== w.replace(/\s+/g, "")) fail(`${tag}: ${r} = ${x}`); }
  if (!(await page.getByTestId("mb-learn-card").innerText()).includes("Vinç sahada.")) fail(`${tag}: example`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("mb-learn-card").scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/learn_phone_card_${tag}.png` });
  await page.getByTestId("mb-learn-good").click();
  await page.waitForFunction(() => document.querySelector('[data-testid="mb-learn-card"]')?.textContent?.includes("kaç ton?"));
  if (!(await page.getByTestId("mb-learn-card").innerText()).includes("2 left")) fail(`${tag}: next card count`);
  if ((await page.getByTestId("mb-learn-good").count()) !== 0) fail(`${tag}: next card starts hidden`);
  for (const r of ["again", "easy"]) { await page.getByTestId("mb-learn-flip").click(); await page.getByTestId("mb-learn-" + r).click(); await page.waitForTimeout(150); }
  await page.getByTestId("mb-learn-done").waitFor();
  await page.getByTestId("mb-learn-done").scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/learn_phone_done_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "learn phone shots OK");
process.exit(problems ? 1 : 0);
})();
