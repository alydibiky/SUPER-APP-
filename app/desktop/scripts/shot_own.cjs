// DOC-U5 (Ali's OK U1–U8, 2026-12-06): your own files in the chat. 📎 menu (Files… / A folder… + the type
// table), a dropped folder as one chip, recent files, "Use these" for a named file, and the result cards R1–R3.
// Preview stand-ins only (nothing is read from disk). English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_own.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();
async function chat(width, scheme) {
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
}
const done = (page) => page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`); };

for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  // U1 + U3 + U4: the 📎 menu with the type table, and the recent files
  let page = await chat(width, scheme);
  const recent = clean(await page.getByTestId("recent-row").innerText());
  if (!recent.startsWith("Your recent files: PDF Quote Al-Sayer.pdf DOCX Letter Al-Sayer.docx")) fail(`${tag}: recent: ${recent}`);
  await page.getByTestId("attach-btn").click();
  await page.getByTestId("attach-types").locator("summary").click();
  const menu = clean(await page.getByTestId("attach-menu").innerText());
  if (!menu.includes("Files… (any type, several at once)") || !menu.includes("A folder… (every file inside)") || !menu.includes("can't open it yet")) fail(`${tag}: menu: ${menu}`);
  await sideways(page, tag + " menu");
  await page.screenshot({ path: `${out}/own_menu_${tag}.png` });
  await page.keyboard.press("Escape");
  await page.getByTestId("attach-btn").click();
  // U2: the drop area, then a dropped folder → one chip
  await page.getByTestId("chat-screen").dispatchEvent("dragenter", { dataTransfer: await page.evaluateHandle(() => { const d = new DataTransfer(); d.items.add(new File(["x"], "a.pdf")); return d; }) });
  await page.getByTestId("drop-zone").waitFor();
  if (width === 1280) await page.screenshot({ path: `${out}/own_drop_${tag}.png` });
  await page.evaluate(() => window.__previewDrop("invoices"));
  await page.getByTestId("drop-zone").waitFor({ state: "detached" }).catch(() => fail(`${tag}: drop zone stayed`));
  const chip = clean(await page.getByTestId("attach-chip").first().innerText());
  if (chip !== "📁 Invoices Nov · 12 PDFs · 17 pages ×") fail(`${tag}: chip: ${chip}`);
  await ask(page, "Put all of them in one PDF, in date order");
  await done(page);
  const sent = clean(await page.getByTestId("turn-files").last().innerText());
  if (sent !== "📁 Invoices Nov · 12 PDFs · 17 pages") fail(`${tag}: sent chip: ${sent}`);
  if (await page.getByTestId("attach-chips").count()) fail(`${tag}: chips stayed in the type box`);
  const info = clean(await page.getByTestId("own-info").last().innerText());
  if (info !== "New copy · 17 pages = 12 files (1+1+2+1+3+1+1+2+1+1+1+2) · your 12 files were not changed") fail(`${tag}: merge: ${info}`);
  await sideways(page, tag + " merge");
  await page.screenshot({ path: `${out}/own_merge_${tag}.png` });
  await page.close();

  // U5: name a file in words → "I found these" → Use these 2 → merged (1 + 2 = 3 pages)
  page = await chat(width, scheme);
  await ask(page, "Merge the Al-Sayer quote with the Terms");
  const card = page.getByTestId("own-ask");
  await card.waitFor();
  const a = clean(await card.innerText());
  if (!a.startsWith("I found these in Documents/Super App: PDF Quote Al-Sayer.pdf · 0.0 MB PDF Terms.pdf · 0.0 MB Use these 2 Choose other files…")) fail(`${tag}: ask: ${a}`);
  if (width === 1280 || scheme === "light") await page.screenshot({ path: `${out}/own_ask_${tag}.png` });
  await card.getByTestId("own-ask-yes").click();
  await done(page);
  const m = clean(await page.getByTestId("own-info").last().innerText());
  if (m !== "New copy · 3 pages = 2 files (1+2) · your 2 files were not changed") fail(`${tag}: named merge: ${m}`);
  await page.close();

  // R1, R2, R3 result cards
  for (const [code, text, want] of [
    ["r1", "Make it 7 days instead of 5", "New copy · 3 changes: “5 days” → “7 days”, “6,000.000” → “8,400.000”, “6,350.000” → “8,750.000” · your file was not changed"],
    ["r2", "Fill it for the Al-Sayer job, LTM 1100, 6 Dec", "New copy · 3 of 5 boxes filled: Client = مجموعة الساير · Crane = LTM 1100 · Date = 06/12/2026 · left empty: Permit no., Signature"],
    ["r3", "Split it: pages 1–4, then 5–12", "2 new files · 4 + 8 = 12 pages · your file was not changed"],
  ]) {
    page = await chat(width, scheme);
    await page.getByTestId("recent-file").filter({ hasText: code === "r1" ? "Letter Al-Sayer.docx" : code === "r2" ? "KOC permit form.pdf" : "Fleet hours.xlsx" }).first().click();
    if (code === "r3") { await page.getByTestId("attach-remove").click(); await page.getByTestId("recent-more").click(); await page.getByTestId("recent-file").filter({ hasText: "Fleet brochure.pdf" }).click(); }
    await ask(page, text);
    await done(page);
    const got = clean(await page.getByTestId("own-info").last().innerText());
    if (got !== want) fail(`${tag} ${code}: ${got}`);
    await sideways(page, `${tag} ${code}`);
    if (width === 1280 || scheme === "light") await page.screenshot({ path: `${out}/own_${code}_${tag}.png` });
    await page.close();
  }
}
await browser.close();
if (problems) { console.error(`${problems} problem(s)`); process.exit(1); }
console.log("own files screenshots OK");
})();
