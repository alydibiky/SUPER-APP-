// Phone app (Ali's U5–U7): Chats, an open chat, Voice notes (waiting → sent → done, N-E marks), Libraries
// (96.9 MB), no-line card, and Connect. Preview stand-ins only. English, light + dark, 390 px (and 1280 to check
// it stays one tidy column). Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_mobile.cjs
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
  await page.getByTestId("mobile").waitFor();
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  const line = await page.getByTestId("mb-line").innerText();
  if (line !== "Connected · tunnel · PX13") fail(`${tag}: line ${line}`);
  if ((await page.getByTestId("mb-chatrow").count()) !== 3) fail(`${tag}: chats`);
  if (!(await page.getByTestId("mb-waiting").innerText()).includes("2")) fail(`${tag}: waiting`);
  await page.screenshot({ path: `${out}/mobile_chats_${tag}.png` });
  await page.getByTestId("mb-chatrow").first().click();
  await page.getByTestId("mb-turn").nth(2).waitFor();
  if (!(await page.getByTestId("mb-chat").innerText()).includes("18.6 t at 12 m")) fail(`${tag}: chat`);
  await page.screenshot({ path: `${out}/mobile_chat_${tag}.png` });
  await page.getByTestId("mb-tab-voice").click();
  if ((await page.getByTestId("mb-voice").count()) !== 3) fail(`${tag}: voices`);
  if ((await page.getByTestId("tr-word").count()) !== 1 || (await page.getByTestId("tr-word").innerText()) !== "48") fail(`${tag}: N-E mark`);
  await page.screenshot({ path: `${out}/mobile_voice_${tag}.png` });
  await page.getByTestId("mb-tab-libs").click();
  if ((await page.getByTestId("mb-mb").innerText()) !== "On the phone: 96.9 MB (chats + the libraries ticked)") fail(`${tag}: MB`);
  await page.getByRole("textbox").fill("load at 12 m");
  await page.getByRole("button", { name: "Search", exact: true }).click();
  if (!(await page.getByTestId("mb-hit").first().innerText()).includes("p. 187")) fail(`${tag}: search`);
  await page.screenshot({ path: `${out}/mobile_libs_${tag}.png` });
  await page.close();
}
if (problems) { console.error(`mobile screenshots: ${problems} problems`); process.exit(1); }
console.log("mobile screenshots: all checks pass");
await browser.close();
})();
