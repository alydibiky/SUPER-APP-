// DOC-U4 (Ali's tick 2026-12-06): a Word file with no LibreOffice → the card says why there are no page pictures →
// "Get LibreOffice" → size + licence → Download / Not now → progress → ready. Also a refused download (checksum)
// and Not now. Nothing is fetched in the preview (a stand-in plays the steps). English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_office.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "");
async function open(width, scheme, failCode) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((f) => { try { localStorage.setItem("sa_lang", "en"); } catch {} if (f) globalThis.__SA_OFFICE_FAIL = f; }, failCode ?? "");
  await page.goto(base);
  await page.getByTestId("type-box").fill("Write the Al-Sayer letter in Word, in Arabic");
  await page.getByTestId("type-box").press("Enter");
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  return page;
}
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}${width === 390 ? "_390" : ""}`;
  const page = await open(width, scheme);
  const card = page.getByTestId("file-card").last();
  const offer = card.getByTestId("office-offer");
  if (!clean(await offer.innerText()).startsWith("No page pictures yet: Word pages are drawn by LibreOffice (free)")) fail(`${tag}: offer line`);
  await card.getByTestId("office-get").click();
  const ask = clean(await card.getByTestId("office-ask").innerText());
  if (!ask.startsWith("Download LibreOffice 26.8.3? 357 MB, free (MPL-2.0 licence).")) fail(`${tag}: ask: ${ask}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`);
  if (width === 1280) await card.screenshot({ path: `${out}/office_ask_${tag}.png` });
  else await page.screenshot({ path: `${out}/office_ask_phone_${scheme}.png` });
  await card.getByTestId("office-download").click();
  const pr = clean(await card.getByTestId("office-progress").innerText());
  if (!/^Downloading LibreOffice: \d+ MB of 357 MB \(\d+%\)/.test(pr)) fail(`${tag}: progress: ${pr}`);
  if (width === 1280 && scheme === "light") await card.screenshot({ path: `${out}/office_progress_light.png` });
  await card.getByTestId("office-ready").waitFor({ timeout: 5000 });
  if (width === 1280) await card.screenshot({ path: `${out}/office_ready_${tag}.png` });
  await page.close();
}
// a refused download: the reason in plain words + Try again
{
  const page = await open(1280, "light", "checksum");
  const card = page.getByTestId("file-card").last();
  await card.getByTestId("office-get").click();
  await card.getByTestId("office-download").click();
  const f = clean(await card.getByTestId("office-failed").innerText());
  if (!f.startsWith("The download didn't match LibreOffice's published checksum")) fail(`failed line: ${f}`);
  if ((await card.getByTestId("office-retry").count()) !== 1) fail("no Try again");
  await card.screenshot({ path: `${out}/office_failed_light.png` });
  await page.close();
}
// Not now: the card goes quiet, nothing downloaded
{
  const page = await open(1280, "dark");
  const card = page.getByTestId("file-card").last();
  await card.getByTestId("office-get").click();
  await card.getByTestId("office-notnow").click();
  if ((await card.getByTestId("office-offer").count()) !== 0) fail("Not now did not hide the card");
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "LibreOffice screenshots OK");
process.exit(problems ? 1 : 0);
})();
