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
  // home (U6 tiles + U7 waiting list)
  if ((await page.getByTestId("mb-qitem").count()) !== 4) fail(`${tag}: waiting list`);
  if (!(await page.getByTestId("mb-queue").innerText()).includes("sent")) fail(`${tag}: queue states`);
  // PF8: the batch (6 photos, smaller copies sent 3.1 of 14.4 MB), files, and Send all now = 22.8 MB
  if ((await page.getByTestId("mb-batch").count()) !== 1) fail(`${tag}: batch row`);
  if (!(await page.getByTestId("mb-batch").innerText()).includes("Smaller copies sent (3.1 MB). Originals (14.4 MB) go on Wi-Fi.")) fail(`${tag}: batch MB`);
  if (!(await page.getByTestId("mb-note").innerText()).includes("Site report made: 2026-12-08 Ahmadi GC-15 report.pdf")) fail(`${tag}: report note`);
  if ((await page.getByTestId("mb-sendall").innerText()) !== "Send all now on 4G (22.8 MB)") fail(`${tag}: send all`);
  await page.screenshot({ path: `${out}/mobile_home_${tag}.png` });
  // PF1/PF2: photos → site typed once → the 4 choices, the last one for this site first; Ask says it needs the model
  await page.getByTestId("mb-tile-photos").click();
  const jpg = Buffer.from([0xff, 0xd8, 0xff, 0xe0, 1, 2, 3]);
  await page.locator('[data-testid="mb-photos"] input[type=file]:not([capture])').setInputFiles([1, 2, 3].map((k) => ({ name: `IMG_${k}.jpg`, mimeType: "image/jpeg", buffer: jpg })));
  await page.getByTestId("mb-batchask").waitFor();
  if (!(await page.getByTestId("mb-batchask").innerText()).includes("3 photos · what now?")) fail(`${tag}: what now`);
  await page.getByTestId("mb-site").fill("Ahmadi GC-15");
  await page.waitForTimeout(200);
  if (!(await page.getByTestId("mb-choice-report").getAttribute("class"))?.includes("on")) fail(`${tag}: last choice not offered first`);
  if (!(await page.getByTestId("mb-choice-ask").innerText()).includes("needs the picture model")) fail(`${tag}: ask says the model is needed`);
  await page.screenshot({ path: `${out}/mobile_photos_${tag}.png`, fullPage: true });
  await page.getByTestId("mb-sendphotos").click();
  await page.waitForTimeout(300);
  if ((await page.getByTestId("mb-batch").count()) !== 2) fail(`${tag}: new batch not in the list`);
  // PF6: files
  await page.getByTestId("mb-tile-files").click().catch(() => {});
  await page.getByTestId("mb-tab-home").click();
  await page.getByTestId("mb-tile-files").click();
  if ((await page.getByTestId("mb-fileout").count()) !== 2) fail(`${tag}: files`);
  if (!(await page.getByTestId("mb-files").innerText()).includes("waiting for Wi-Fi")) fail(`${tag}: big file waits`);
  await page.screenshot({ path: `${out}/mobile_files_${tag}.png`, fullPage: true });
  await page.getByTestId("mb-sendall").click();
  await page.waitForTimeout(200);
  if (await page.getByTestId("mb-sendall").count()) fail(`${tag}: send all stays`);
  await page.getByTestId("mb-tab-home").click();
  await page.getByTestId("mb-tile-chat").click();
  if ((await page.getByTestId("mb-chatrow").count()) !== 3) fail(`${tag}: chats`);
  if (!(await page.getByTestId("mb-waiting").innerText()).includes("2")) fail(`${tag}: waiting`);
  await page.screenshot({ path: `${out}/mobile_chats_${tag}.png` });
  await page.getByTestId("mb-chatrow").first().click();
  await page.getByTestId("mb-turn").nth(2).waitFor();
  if (!(await page.getByTestId("mb-chat").innerText()).includes("18.6 t at 12 m")) fail(`${tag}: chat`);
  await page.screenshot({ path: `${out}/mobile_chat_${tag}.png` });
  // PF7 (B4): the quote chat keeps the files the laptop made
  await page.getByRole("button", { name: /Chats/ }).first().click();
  await page.getByTestId("mb-chatrow").nth(1).click();
  await page.getByTestId("mb-backs").waitFor();
  if ((await page.getByTestId("mb-back").count()) !== 2) fail(`${tag}: files back`);
  await page.screenshot({ path: `${out}/mobile_backs_${tag}.png`, fullPage: true });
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
  // connect screen (U1): scan the QR, or a code that needs the QR first
  await page.goto(base + "?phone&line=unpaired");
  await page.getByTestId("mb-connect").waitFor();
  await page.getByTestId("mb-pair").click();
  if (!(await page.getByTestId("mb-why").innerText()).includes("not a Super App code")) fail(`${tag}: empty code message`);
  await page.locator(".minput").fill("482 913");
  await page.getByTestId("mb-pair").click();
  if (!(await page.getByTestId("mb-why").innerText()).includes("QR code the first time")) fail(`${tag}: code-before-QR message`);
  await page.screenshot({ path: `${out}/mobile_connect_${tag}.png` });
  await page.getByTestId("mb-scan").click();
  if (!(await page.getByTestId("mb-emojis").innerText()).includes("🐪")) fail(`${tag}: scan pairs`);
  if (await page.getByTestId("mb-why").count()) fail(`${tag}: old message left after pairing`);
  await page.close();
}
if (problems) { console.error(`mobile screenshots: ${problems} problems`); process.exit(1); }
console.log("mobile screenshots: all checks pass");
await browser.close();
})();
