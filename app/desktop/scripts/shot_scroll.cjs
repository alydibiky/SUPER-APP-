// Scroll like Claude (Ali 2026-12-10: "the sidebar and the things doesnt go down while i scroll"): with a long chat,
// the mouse wheel moves only the messages; the sidebar, the composer and the status bar stay exactly where they are,
// and the window itself never scrolls. Before the fix the whole window scrolled (sidebar moved 1,559 px).
// 1280 and 390 px (phone: no sidebar), several heights, light + dark.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_scroll.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const [width, height] of [[1280, 800], [1440, 900], [990, 640], [390, 800]]) for (const scheme of ["light", "dark"]) {
  const tag = `${width}x${height}_${scheme}`;
  const page = await browser.newPage({ viewport: { width, height }, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.goto(base);
  for (let i = 0; i < 4; i++) {
    const box = page.getByTestId(i ? "chat-input" : "type-box");
    await box.fill("Explain gold karats");
    await box.press("Enter");
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 20000 });
  }
  const where = () => page.evaluate(() => {
    const g = (q) => { const e = document.querySelector(q); if (!e) return "none"; const r = e.getBoundingClientRect(); return `${Math.round(r.top)}:${Math.round(r.bottom)}`; };
    return { side: g(".side"), composer: g("[data-testid=chat-input]"), status: g(".status"), win: document.scrollingElement.scrollTop, chat: document.querySelector(".page")?.scrollTop ?? -1 };
  });
  const a = await where();
  await page.mouse.move(width / 2, height / 3);
  for (let i = 0; i < 12; i++) await page.mouse.wheel(0, -400);
  await page.waitForTimeout(300);
  const b = await where();
  if (b.win !== 0 || a.win !== 0) fail(`${tag}: the whole window scrolled (${a.win} → ${b.win})`);
  for (const k of ["side", "composer", "status"]) if (a[k] !== b[k]) fail(`${tag}: the ${k} moved while scrolling (${a[k]} → ${b[k]})`);
  if (!(a.chat > 0 && b.chat < a.chat)) fail(`${tag}: the messages didn't scroll (${a.chat} → ${b.chat})`);
  const c = await page.getByTestId("chat-input").boundingBox();
  if (!c || c.y + c.height > height) fail(`${tag}: the composer is below the window`);
  if (width === 1280) await page.screenshot({ path: `${out}/scroll_top_${scheme}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "Scroll OK");
process.exit(problems ? 1 : 0);
})();
