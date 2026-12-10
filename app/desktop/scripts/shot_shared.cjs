// Phone: Share › Super App (Task 26 screen, Ali 2026-12-10 "do what's best": the S5 photo sheet + one Add for files).
// WhatsApp / Gallery / Files hand over 3 photos, a PDF and one too-big video; the sheet asks the site once and one
// choice, and (SH2) where the PDF goes, adds the 4 good ones, clears the too-big one; "Don't add" clears all. 390 + 1280, light + dark.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_shared.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const inbox = { skipped: 0, items: [
  { id: "1765360000000-0", name: "IMG-20261210-WA0004.jpg", kind: "photo", bytes: 2400000, problem: null },
  { id: "1765360000000-1", name: "IMG-20261210-WA0005.jpg", kind: "photo", bytes: 2100000, problem: null },
  { id: "1765360000000-2", name: "IMG-20261210-WA0006.jpg", kind: "photo", bytes: 1900000, problem: null },
  { id: "1765360000000-3", name: "Quote Delta Steel.pdf", kind: "pdf", bytes: 350000, problem: null },
  { id: "1765360000000-4", name: "VID-20261210-WA0001.mp4", kind: "file", bytes: 0, problem: "too_big" }] };
for (const width of [390, 1280]) for (const scheme of ["light", "dark"]) for (const way of ["add", "drop"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width, height: 844 }, deviceScaleFactor: width === 390 ? 2 : 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(([s, b]) => { try { localStorage.setItem("sa_theme", s); localStorage.setItem("sa_pv_shared", b); localStorage.removeItem("sa_last_site"); } catch {} }, [scheme, JSON.stringify(inbox)]);
  await page.goto(base + "?phone");
  const sheet = page.getByTestId("mb-shared");
  await sheet.waitFor();
  const txt = await sheet.innerText();
  if (!txt.includes("Photos: 3 · Files: 1")) fail(`${tag}: counts: ${txt}`);
  if ((await page.getByTestId("mb-shared-item").count()) !== 5) fail(`${tag}: items listed`);
  if (!txt.includes("too big (over 22 MB), not added")) fail(`${tag}: too-big line`);
  for (const m of ["2.4 MB", "2.1 MB", "1.9 MB", "0.4 MB"]) if (!txt.includes(m)) fail(`${tag}: size ${m} missing: ${txt}`);
  const gold = await page.getByTestId("mb-shared-add").evaluate((b) => getComputedStyle(b).backgroundImage + getComputedStyle(b).backgroundColor);
  const plain = await page.getByTestId("mb-shared-drop").evaluate((b) => getComputedStyle(b).backgroundImage + getComputedStyle(b).backgroundColor);
  if (gold === plain) fail(`${tag}: Add is not gold`);
  if (await page.getByTestId("mb-shared-add").isEnabled()) fail(`${tag}: Add before the site + choice`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  if (way === "drop") {
    await page.getByTestId("mb-shared-drop").click();
    await sheet.waitFor({ state: "detached" });
    await page.close(); continue;
  }
  await page.getByTestId("mb-shared-site").fill("Ahmadi GC-15");
  await page.getByTestId("mb-shared-choice-report").click();
  // SH2: the PDF asks where it goes: Open in PDF · Library · Ask about it · Just save, the first one picked
  const dests = await page.getByTestId("mb-shared-dests").innerText();
  for (const d of ["Open in PDF", "Library", "Ask about it", "Just save"]) if (!dests.includes(d)) fail(`${tag}: place ${d} missing: ${dests}`);
  if (dests.includes("Transcriber")) fail(`${tag}: Transcriber offered for a PDF`);
  if (!(await page.getByTestId("mb-shared-dest-pdf").getAttribute("class"))?.includes("on")) fail(`${tag}: Open in PDF not picked first`);
  await page.getByTestId("mb-shared-dest-library").click();
  if ((await page.getByTestId("mb-shared-add").innerText()) !== "Add 4") fail(`${tag}: Add count`);
  await page.screenshot({ path: `${out}/mobile_shared_${tag}.png`, fullPage: true });
  await page.getByTestId("mb-shared-add").click();
  await sheet.waitFor({ state: "detached" });
  const done = await page.getByTestId("mb-shared-added").innerText();
  if (!done.includes("Added to the waiting list: 4")) fail(`${tag}: added line: ${done}`);
  const home = await page.getByTestId("mb-home").innerText();
  if (!home.includes("Quote Delta Steel.pdf")) fail(`${tag}: the PDF is not in the waiting list`);
  await page.screenshot({ path: `${out}/mobile_shared_added_${tag}.png` });
  await page.close();
}
await browser.close();
if (problems) { console.error(`shared screenshots: ${problems} problems`); process.exit(1); }
console.log("shared screenshots: all checks pass");
})();
