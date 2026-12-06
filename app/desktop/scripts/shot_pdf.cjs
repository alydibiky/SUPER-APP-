// PDF like Claude (PDF-U1, DOC-U1–U3, Ali's ticks 2026-12-06): "Make the Al-Sayer PDF in Arabic" → try 1 had a
// table too wide (code caught it, the AI fixed it) → money check → card with the real page picture, "✓ Page looked
// at…" and "✎ Fixed before showing you…". English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_pdf.cjs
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
  await page.getByTestId("type-box").fill("Make the Al-Sayer PDF in Arabic: LTM 1100 5 days at 1,200 KWD + transport 350");
  await page.getByTestId("type-box").press("Enter");
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("file-money").waitFor({ timeout: 10000 });
  const t1 = clean(await page.locator(".turn").last().innerText());
  if (!t1.includes("The pages had 2 problems: the AI is fixing them (try 1 of 3)")) fail(`${tag}: try 1 line: ${t1}`);
  await page.getByTestId("file-money-yes").click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const card = page.getByTestId("file-card").last();
  if (clean(await card.getByTestId("file-name").innerText()) !== "Quote Al-Sayer.pdf") fail(`${tag}: name`);
  const info = clean(await card.innerText());
  if (!info.includes("Arabic, right-to-left · Nile gold look")) fail(`${tag}: DS-W look line: ${info.slice(0, 200)}`);
  if ((await card.locator("[data-testid=file-pages] img").count()) !== 1) fail(`${tag}: page picture`);
  const ok = await card.locator("[data-testid=file-pages] img").evaluate((i) => i.complete && i.naturalWidth > 100);
  if (!ok) fail(`${tag}: picture not drawn`);
  const pc = clean(await card.getByTestId("file-pagecheck").innerText());
  if (pc !== "✓ Page looked at: every word and number is there · nothing cut off at the edges") fail(`${tag}: page check: ${pc}`);
  const fx = clean(await card.getByTestId("file-fixed").innerText());
  if (!fx.startsWith("✎ Fixed before showing you: “C7” is missing or cut off")) fail(`${tag}: fixed: ${fx}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/pdf_card_${tag}.png` });
  else await page.screenshot({ path: `${out}/pdf_card_phone_${scheme}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "PDF screenshots OK");
process.exit(problems ? 1 : 0);
})();
