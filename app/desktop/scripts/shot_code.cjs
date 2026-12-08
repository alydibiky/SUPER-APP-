// The locked code box in the chat (C-AI, C-U1–U4, Ali's OK 2026-12-05): "average of the day rates" →
// 💻 Ran code in the locked box + Show code + output; "make the rate table" → Save? card → Show code →
// Allow once → saved; again → No → not saved. English (English-first rule), light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_code.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}${width === 390 ? "_390" : ""}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.goto(base);
  const shot = async (name) => { await page.waitForTimeout(150); if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/code_${name}_${tag}.png` }); };
  await page.getByTestId("type-box").fill("What's the average of the day rates 1200, 1350 and 980?");
  await page.getByTestId("type-box").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  await page.setViewportSize({ width, height: 900 });
  const line = await page.getByTestId("tool-run_code").last().innerText();
  if (!line.includes("Ran code in the locked box")) fail(`${tag}: no code line: ${line}`);
  await page.getByTestId("code-details").last().locator("summary").click();
  const shown = await page.getByTestId("code-out").last().innerText();
  if (!shown.includes("1176.6666666666667")) fail(`${tag}: output not shown: ${shown}`);
  await shot("ran");
  // save → asked first
  await page.getByTestId("chat-input").fill("Make the day-rate table and save it");
  await page.getByTestId("chat-input").press("Enter");
  await page.getByTestId("code-ask").waitFor({ timeout: 10000 });
  await page.getByTestId("code-show").click();
  if (!(await page.getByTestId("code-ask-code").innerText()).includes("out/rates.csv")) fail(`${tag}: code not shown on the card`);
  await shot("ask");
  await page.getByTestId("code-allow").click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  if (!(await page.getByTestId("tool-run_code").last().innerText()).includes("saved 1 file")) fail(`${tag}: not saved`);
  await shot("saved");
  await page.getByTestId("chat-input").fill("Make the day-rate table and save it");
  await page.getByTestId("chat-input").press("Enter");
  await page.getByTestId("code-ask").waitFor({ timeout: 10000 });
  await page.getByTestId("code-no").click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const t3 = await page.locator(".turn").last().innerText();
  if (!t3.includes("didn't save")) fail(`${tag}: No not respected: ${t3}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: chat scrolls sideways`);
  if (width === 390) await page.screenshot({ path: `${out}/code_phone_${scheme}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "Code box screenshots OK");
process.exit(problems ? 1 : 0);
})();
