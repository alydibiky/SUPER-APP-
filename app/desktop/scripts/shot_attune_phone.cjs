// PQ2 (Ali's OK 2026-12-10): the Attune "Send?" card on the phone, one at a time with its sums: receipts show the
// amount and budget; the budget shows spent before + each receipt = spent now, and left; "Send asks your fingerprint
// or PIN". Send and Not now move to the next; after 4 answers the card is gone. 390 + 1280, light + dark.
// Usage: npx vite (port 1420), then node scripts/shot_attune_phone.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/\s+/g, " ").trim();
for (const width of [390, 1280]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width, height: 844 }, deviceScaleFactor: width === 390 ? 2 : 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_theme", s); localStorage.removeItem("sa_pv_shared"); } catch {} }, scheme);
  await page.goto(base + "?phone");
  const card = page.getByTestId("mb-attune");
  await card.waitFor();
  let t = clean(await card.innerText());
  if (!t.includes("Send to Attune?") || !t.includes("1 of 4")) fail(`${tag}: head ${t}`);
  if (!t.includes("Receipt “Diesel, Sokhna site” · 1,250 EGP → Site materials (Dec)")) fail(`${tag}: receipt ${t}`);
  if (!t.includes("fingerprint or PIN")) fail(`${tag}: unlock line`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await card.screenshot({ path: `${out}/attune_phone_receipt_${tag}.png` });
  await page.getByTestId("mb-attune-send").click();
  await page.getByTestId("mb-attune-no").click();
  await page.getByTestId("mb-attune-send").click();
  await page.waitForTimeout(200);
  t = clean(await card.innerText());
  if (!t.includes("1 of 1") || !t.includes("Site materials (Dec)") || !t.includes("Spent before 6,200") || !t.includes("Spent now · left 10,300 · 1,700 EGP")) fail(`${tag}: budget ${t}`);
  await card.screenshot({ path: `${out}/attune_phone_budget_${tag}.png` });
  await page.getByTestId("mb-attune-send").click();
  await card.waitFor({ state: "detached" });
  await page.close();
}
await browser.close();
if (problems) { console.error(problems + " problem(s)"); process.exit(1); }
console.log("Attune phone screenshots OK");
})();
