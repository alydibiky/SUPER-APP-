// L (Ali's OK L-U1–L-U5, 2026-12-06): "Correct this" under an answer → Save correction → a follow-up uses it
// ("📘 Used 1 of your corrections", "✓ checked by code"), and the Corrections screen (on/off, Edit, Delete +
// Undo, test results, "Test all again" asks first). Preview stand-ins only. English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_corr.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`); };
async function start(width, scheme) {
  const page = await browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.goto(base);
  await page.getByTestId("type-box").fill("hi");
  await page.getByTestId("type-box").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  return page;
}
async function ask(page, text) {
  await page.getByTestId("chat-input").fill(text);
  await page.getByTestId("chat-input").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
}
async function openCorrections(page, width) {
  if (width === 390) await page.setViewportSize({ width: 1280, height: 900 });
  await page.getByRole("button", { name: "All", exact: true }).click().catch(() => {});
  await page.getByTestId("feat-corrections").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("corrections").waitFor();
}

for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  // L-U1: the wrong answer → Correct this → the card (the mock-up)
  let page = await start(width, scheme);
  await ask(page, "What's the Grove GMK 900 day rate in Kuwait?");
  const wrong = clean(await page.locator(".turn").last().getByTestId("md-answer").innerText());
  if (wrong !== "The Grove GMK 900 day rate in Kuwait is 1,200 KWD (preview).") fail(`${tag}: first answer: ${wrong}`);
  if (await page.locator(".turn").last().getByTestId("corr-used").count()) fail(`${tag}: chip before any correction`);
  await page.locator(".turn").last().getByTestId("corr-this").click();
  await page.getByTestId("corr-input").fill("850.5 KWD per day, from the Al-Sayer quote of 2 Dec");
  const card = clean(await page.getByTestId("corr-card").innerText());
  if (!card.startsWith("What's the right answer?") || !card.includes("Save correction") || !card.includes("Cancel")) fail(`${tag}: card: ${card}`);
  await sideways(page, tag + " card");
  await page.locator(".turn").last().screenshot({ path: `${out}/corr_card_${tag}.png` });
  // a password is refused, never stored
  await page.getByTestId("corr-input").fill("the office card 4111 1111 1111 1111");
  await page.getByTestId("corr-save").click();
  await page.getByTestId("corr-card-err").waitFor();
  await page.getByTestId("corr-input").fill("850.5 KWD per day, from the Al-Sayer quote of 2 Dec");
  await page.getByTestId("corr-save").click();
  const saved = clean(await page.getByTestId("corr-saved").innerText());
  if (!saved.startsWith("📘 Saved.") || !saved.includes("See all corrections")) fail(`${tag}: saved: ${saved}`);
  // L-U3: the follow-up uses it, code's maths, both chips
  await ask(page, "And the Grove for 3 days?");
  const last = page.locator(".turn").last();
  const ans = clean(await last.getByTestId("md-answer").innerText());
  if (ans !== "3 days × 850.5 KWD = 2,551.50 KWD.") fail(`${tag}: follow-up: ${ans}`);
  const chips = clean(await last.getByTestId("corr-used").innerText());
  if (chips !== "📘 Used 1 of your corrections ✓ checked by code") fail(`${tag}: chips: ${chips}`);
  await sideways(page, tag + " used");
  await page.screenshot({ path: `${out}/corr_used_${tag}.png` });
  // the screen: 1 saved, not tested yet; Test all again asks first, then passes
  await openCorrections(page, width);
  if ((await page.locator(".corrrow").count()) !== 1) fail(`${tag}: rows after save`);
  if (clean(await page.getByTestId("corr-check-1").innerText()) !== "Not tested yet") fail(`${tag}: not tested line`);
  if (!clean(await page.getByTestId("corr-count").innerText()).startsWith("1 correction · stored only on this laptop, and in your backups")) fail(`${tag}: count`);
  await page.getByTestId("corr-check-all").click();
  const a = clean(await page.getByTestId("corr-check-ask").innerText());
  if (!a.startsWith("Ask the AI this question again now? It takes about 1 min")) fail(`${tag}: ask: ${a}`);
  await page.getByTestId("corr-check-yes").click();
  await page.getByTestId("corr-done").waitFor();
  if (clean(await page.getByTestId("corr-done").innerText()) !== "1 passed · 0 failed · 0 not run") fail(`${tag}: done`);
  if (!clean(await page.getByTestId("corr-check-1").innerText()).startsWith("✓ Test passed")) fail(`${tag}: pass line`);
  await page.close();

  // L-U2 + L-U4 on a fuller list: on/off, a failed test with what the AI said, Edit, Delete + Undo
  page = await start(width, scheme);
  await page.evaluate(() => window.__previewCorrSeed());
  await openCorrections(page, width);
  if ((await page.locator(".corrrow").count()) !== 3) fail(`${tag}: seeded rows`);
  const f2 = clean(await page.getByTestId("corr-check-2").innerText());
  if (f2 !== "✗ Test failed 5 Dec: the AI answered “The crane driver signs the permit.”") fail(`${tag}: fail line: ${f2}`);
  if (!clean(await page.getByTestId("corr-check-1").innerText()).startsWith("Off:")) fail(`${tag}: off line`);
  await sideways(page, tag + " screen");
  if (width === 1280 || scheme === "light") await page.getByTestId("corrections").screenshot({ path: `${out}/corr_screen_${tag}.png` });
  await page.getByTestId("corr-on-1").check();
  if (clean(await page.getByTestId("corr-check-1").innerText()) !== "Not tested yet") fail(`${tag}: switched on`);
  await page.getByTestId("corr-edit-3").click();
  await page.getByTestId("corr-edit-right").fill("851 KWD per day (new quote 6 Dec)");
  await page.getByTestId("corr-edit-save").click();
  if (!clean(await page.getByTestId("corr-3").innerText()).includes("851 KWD per day (new quote 6 Dec)")) fail(`${tag}: edit`);
  await page.getByTestId("corr-del-2").click();
  await page.getByTestId("corr-undo").waitFor();
  if ((await page.locator(".corrrow").count()) !== 2) fail(`${tag}: delete`);
  await page.getByTestId("corr-undo-btn").click();
  if ((await page.locator(".corrrow").count()) !== 3) fail(`${tag}: undo`);
  await page.close();
}
await browser.close();
if (problems) { console.error(`${problems} problem(s)`); process.exit(1); }
console.log("corrections screenshots OK");
})();
