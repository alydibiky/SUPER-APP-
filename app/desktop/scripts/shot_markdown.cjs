// Answers drawn like Claude's (Ali 2026-12-10: "look how it writes, i want it like claude in the answering"):
// headings, bold, lists and tables are drawn, never shown as raw **, ## or |---|. Light + dark, 1280 and 390 px.
// (Preview answer "Explain gold karats"; the real answers come from the model and go through the same markdown.tsx.)
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_markdown.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}${width === 390 ? "_390" : ""}`;
  const page = await browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.goto(base);
  await page.getByTestId("type-box").fill("Explain gold karats");
  await page.getByTestId("type-box").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 20000 });
  const turn = page.locator(".turn").last();
  const text = await turn.innerText();
  if (/\*\*|^#|\|---/m.test(text)) fail(`${tag}: raw markdown shown: ${text.slice(0, 200)}`);
  // "## …" is drawn as h3 on purpose (an answer's heading never outranks the page's own title)
  if ((await turn.locator(".md h3").count()) !== 1 || (await turn.locator(".md h4").count()) !== 1) fail(`${tag}: headings not drawn`);
  if ((await turn.locator(".md table tr").count()) !== 4) fail(`${tag}: table not drawn as 4 rows`);
  if ((await turn.locator(".md ol li").count()) !== 2 || (await turn.locator(".md ul li").count()) !== 2) fail(`${tag}: lists not drawn`);
  if ((await turn.locator(".md strong").count()) < 5) fail(`${tag}: bold not drawn`);
  if (await turn.locator(".md a, .md script").count()) fail(`${tag}: a link or script in the answer`);
  const align = await turn.locator(".md table tr").nth(1).locator("td").nth(1).evaluate((e) => getComputedStyle(e).textAlign);
  if (align !== "right" && align !== "end") // "end" = right in English, left in Arabic (right for numbers either way)
     fail(`${tag}: the number column (---:) isn't right-aligned: ${align}`);
  // a header word never splits across lines ("Kara / t" on the phone, found 2026-12-10)
  for (const h of await turn.locator(".md th").all()) if ((await h.evaluate((e) => e.getClientRects().length && e.scrollHeight)) > 40) fail(`${tag}: a table header broke onto 2 lines`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: page scrolls sideways`);
  await page.waitForTimeout(150);
  await turn.screenshot({ path: `${out}/markdown_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "Markdown screenshots OK");
process.exit(problems ? 1 : 0);
})();
