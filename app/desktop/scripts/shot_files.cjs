// Files in the chat (F-AI, F-U1–U4, Ali's word 2026-12-05): "Make the Al-Sayer Excel" → money check first
// (code's numbers, total 9,834.23) → "Looks right, make it" → file card (5 formulas ✓, Open / Folder);
// again → Edit → nothing made; "Write the Word letter" → Arabic Word card with the letterhead template.
// English, light + dark, 1280 + 390. Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_files.cjs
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
  await page.getByTestId("type-box").fill("Make the Al-Sayer Excel: LTM 1100 5 days at 1,200 KWD, Grove 3 days at 850.5, VAT 15%");
  await page.getByTestId("type-box").press("Enter");
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("file-money").waitFor({ timeout: 10000 });
  const lines = clean(await page.getByTestId("file-money-lines").innerText());
  if (!lines.includes("Total") || !lines.includes("9,834.23") || !lines.includes("1,282.73")) fail(`${tag}: money lines: ${lines}`);
  if (await page.getByTestId("file-card").count()) fail(`${tag}: a file before the tap`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/files_money_${tag}.png` });
  await page.getByTestId("file-money-yes").click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const card = page.getByTestId("file-card").last();
  if (clean(await card.getByTestId("file-name").innerText()) !== "Quote Al-Sayer.xlsx") fail(`${tag}: name`);
  if (clean(await card.getByTestId("file-info").innerText()) !== "5 formulas · ✓ all checked") fail(`${tag}: info: ${await card.getByTestId("file-info").innerText()}`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/files_card_${tag}.png` });
  // Edit → nothing made
  await page.getByTestId("chat-input").fill("Make the Al-Sayer Excel again");
  await page.getByTestId("chat-input").press("Enter");
  await page.getByTestId("file-money").waitFor({ timeout: 10000 });
  await page.getByTestId("file-money-edit").click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const t2 = await page.locator(".turn").last().innerText();
  if (!t2.includes("Not made: you tapped Edit")) fail(`${tag}: Edit: ${t2}`);
  if (await page.locator(".turn").last().getByTestId("file-card").count()) fail(`${tag}: card after Edit`);
  // Arabic Word letter, no money question
  await page.getByTestId("chat-input").fill("Write the Word letter to Al-Sayer in Arabic");
  await page.getByTestId("chat-input").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const w = clean(await page.getByTestId("file-card").last().innerText());
  if (!w.includes("Letter Al-Sayer.docx") || !w.includes("Arabic, right-to-left · template: Adrighem letter.docx")) fail(`${tag}: word: ${w}`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/files_word_${tag}.png` });
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`);
  if (width === 390) await page.screenshot({ path: `${out}/files_phone_${scheme}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "Files screenshots OK");
process.exit(problems ? 1 : 0);
})();
