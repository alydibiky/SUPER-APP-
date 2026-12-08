// OCR-U1–U7 (Ali's OK 2026-12-08): the gold line on a library, the one ask sheet (parts, sizes, licences add up to
// 122.6 MB), downloading, reading with Pause and the bottom bar, the done note, a failed check, the chat's line, and
// Settings · Add-ons before / after. Preview stand-ins only. English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_ocr.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`); };
async function start(width, scheme) {
  const page = await browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  return page;
}
async function open(page, width, feat) {
  if (width === 390) await page.setViewportSize({ width: 1280, height: 900 });
  await page.getByRole("button", { name: "All", exact: true }).click().catch(() => {});
  await page.getByTestId(feat).click();
  await page.setViewportSize({ width, height: 900 });
}
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await start(width, scheme);
  // OCR-U1: the gold line
  await open(page, width, "feat-libraries");
  await page.getByTestId("lib-item").filter({ hasText: "Crane manuals" }).click();
  const line = page.getByTestId("ocr-line");
  await line.waitFor();
  const lt = clean(await line.innerText());
  if (!lt.startsWith("🖼 46 pages in “LTM 1100 service manual (scan)” are scanned pictures and can't be searched yet.")) fail(`${tag}: line: ${lt}`);
  if ((await page.getByTestId("lib-not-searchable").count()) !== 1) fail(`${tag}: no "Not searchable yet" tag`);
  await sideways(page, tag + " line");
  await page.locator(".libmain").screenshot({ path: `${out}/ocr_line_${tag}.png` });
  // OCR-U5: the ask sheet
  await page.getByTestId("ocr-read").click();
  const ask = page.getByTestId("ocr-ask");
  await ask.waitFor();
  if (clean(await page.getByTestId("ocr-total").innerText()) !== "122.6") fail(`${tag}: total ${await page.getByTestId("ocr-total").innerText()}`);
  if (clean(await page.getByTestId("ocr-yes").innerText()) !== "Download and read 46 pages") fail(`${tag}: button`);
  if ((await ask.locator("tbody tr").count()) !== 8) fail(`${tag}: rows`);
  await sideways(page, tag + " ask");
  await ask.screenshot({ path: `${out}/ocr_ask_${tag}.png` });
  // downloading (nothing before the gold button)
  await page.getByTestId("ocr-yes").click();
  await page.getByTestId("ocr-downloading").waitFor();
  await ask.screenshot({ path: `${out}/ocr_downloading_${tag}.png` });
  // a failed check
  await page.evaluate(() => window.__ocr.set({ state: "failed", error: "checksum" }));
  const f = page.getByTestId("ocr-fail");
  await f.waitFor();
  if (!clean(await f.innerText()).includes("Nothing was installed and none of your books changed.")) fail(`${tag}: fail text`);
  await f.screenshot({ path: `${out}/ocr_fail_${tag}.png` });
  // OCR-U6/U7: passed → reading at once, progress on the book, the bottom bar
  await page.evaluate(() => { window.__ocr.set({ state: "installed", on_disk: 290_400_000 }); window.__ocr.tell({ id: "p-crane", book: 4, title: "LTM 1100 service manual (scan)", page: 10, pages: 46 }); });
  await page.waitForTimeout(5000); // 2 pages in 5 s → 34 pages left ≈ 1 min 25 s
  await page.evaluate(() => window.__ocr.tell({ id: "p-crane", book: 4, title: "LTM 1100 service manual (scan)", page: 12, pages: 46 }));
  const prog = page.getByTestId("ocr-progress");
  await prog.waitFor();
  const rl = clean(await page.getByTestId("ocr-reading").innerText());
  if (!/^Reading 12 of 46 · about 1 min (2[05]|30) s left$/.test(rl)) fail(`${tag}: reading line ${rl}`);
  const bar = clean(await page.getByTestId("ocr-bar").innerText());
  if (bar !== "🖼 Reading scanned pages 12 of 46") fail(`${tag}: bar ${bar}`);
  if ((await page.getByTestId("ocr-line").count()) !== 0) fail(`${tag}: gold line still shown while reading`);
  await sideways(page, tag + " reading");
  await page.locator(".libmain").screenshot({ path: `${out}/ocr_reading_${tag}.png` });
  if (width === 1280) await page.getByTestId("status-bar").screenshot({ path: `${out}/ocr_bar_${tag}.png` });
  // the done note
  await page.evaluate(() => { window.__ocr.tell({ id: "p-crane", book: 4, done: { read: 46, empty: ["7", "19", "33"] } }); window.__ocr.tell({ id: "p-crane", finished: true, read: 46, empty: 3 }); });
  const done = page.getByTestId("ocr-done");
  await done.waitFor();
  const dt = clean(await done.innerText());
  if (!dt.includes("✓ 46 scanned pages read · now searchable") || !dt.includes("3 pages had almost no readable text (photos or drawings): p. 7, 19, 33")) fail(`${tag}: done ${dt}`);
  if ((await page.getByTestId("ocr-bar").count()) !== 0) fail(`${tag}: bar after the end`);
  await done.screenshot({ path: `${out}/ocr_done_${tag}.png` });
  // OCR-U4: Settings · Add-ons, after (Ready, Remove… asks first), then before
  await open(page, width, "feat-settings");
  const add = page.getByTestId("set-addons");
  await add.waitFor();
  const al = clean(await page.getByTestId("addon-ocr-line").innerText());
  if (al !== "Downloaded · 290 MB on disk · versions and fingerprints checked") fail(`${tag}: addon ${al}`);
  await page.getByTestId("addon-ocr-remove").click();
  await page.getByTestId("addon-ocr-ask").waitFor();
  await sideways(page, tag + " addons");
  await add.screenshot({ path: `${out}/ocr_addons_after_${tag}.png` });
  await page.getByTestId("addon-ocr-yes").click();
  await page.getByTestId("addon-ocr-download").waitFor();
  const bl = clean(await page.getByTestId("addon-ocr-line").innerText());
  if (bl !== "Not downloaded · 122.6 MB download, once") fail(`${tag}: addon before ${bl}`);
  await add.screenshot({ path: `${out}/ocr_addons_before_${tag}.png` });
  await page.close();
  // OCR-U2: the chat's line under a library answer
  const p2 = await start(width, scheme);
  await p2.getByTestId("type-box").fill("What must I check before setting the outriggers?");
  await p2.getByTestId("type-box").press("Enter");
  await p2.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const oc = p2.getByTestId("ocr-chat");
  await oc.waitFor();
  const ct = clean(await oc.innerText());
  if (!ct.startsWith("🖼 “LTM 1100 service manual (scan)” has 46 scanned pages I couldn't search; the answer may be there. Read them? (122.6 MB download, once)")) fail(`${tag}: chat ${ct}`);
  await sideways(p2, tag + " chat");
  await oc.screenshot({ path: `${out}/ocr_chat_${tag}.png` });
  await p2.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "all OCR screen checks passed");
process.exit(problems ? 1 : 0);
})();
