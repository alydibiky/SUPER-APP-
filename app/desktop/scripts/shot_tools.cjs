// The AI's own tools in the chat (X-AI maths, M-AI memory, Ali's OK 2026-12-05 "exactly like Claude"):
// "solve x² − 25x + 150 = 0" → 🧮 the maths line (✓ checked) and code's number check; a wrong number →
// "✎" corrected; "remember the LTM 1100 day rate" → 🧠 Remembered · Undo → removed (to the trash).
// English + Arabic, light + dark, 1280 px and 390 px. (Preview: the real answers come from the model + SymPy.)
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_tools.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const width of [1280, 390]) for (const lang of ["en", "ar"]) for (const scheme of ["light", "dark"]) {
  const tag = `${lang}_${scheme}${width === 390 ? "_390" : ""}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((l) => { try { localStorage.setItem("sa_lang", l); } catch {} }, lang);
  await page.goto(base);
  const ask = async (text) => {
    await page.getByTestId("chat-input").fill(text);
    await page.getByTestId("chat-input").press("Enter");
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  };
  const shot = async (name) => { await page.waitForTimeout(150); if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/tools_${name}_${tag}.png` }); };
  await page.getByTestId("type-box").fill(lang === "ar" ? "حل x² − 25x + 150 = 0" : "Solve x² − 25x + 150 = 0");
  await page.getByTestId("type-box").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  await page.setViewportSize({ width, height: 900 });
  const m = await page.getByTestId("tool-maths").last().innerText();
  // since X-U1–U4 (2026-12-05) the maths result is a card; its new lines are English only for now (Arabic later)
  if (!m.replace(/[\u2068\u2069]/g, "").includes("x = 10 , x = 15") || !m.includes("✓ checked")) fail(`${tag}: maths card wrong: ${m}`);
  const c = await page.getByTestId("tool-check").last().innerText();
  if (!c.includes(lang === "ar" ? "مطابقة" : "match")) fail(`${tag}: check line wrong: ${c}`);
  // Ali 2026-12-10 (steps fold like Claude's): the result card is never folded away, and a lone result gets no box
  if (!(await page.getByTestId("tool-maths").last().isVisible())) fail(`${tag}: maths card hidden in the folded steps`);
  if (await page.locator(".turn").last().getByTestId("steps-box").count()) fail(`${tag}: an empty steps box around a lone result`);
  await shot("maths");
  // a wrong number → told, corrected (✎)
  await ask(lang === "ar" ? "حلها تاني بس غلط" : "Solve it again, wrong this time");
  const c2 = await page.getByTestId("tool-check").last().innerText();
  const a2 = await page.locator(".turn").last().innerText();
  if (!c2.includes("16") || !a2.includes("✎")) fail(`${tag}: wrong number not corrected: ${c2}`);
  if (/x = 16/.test(a2)) fail(`${tag}: the wrong number was shown: ${a2}`);
  await shot("fixed");
  // remember → Undo
  await ask(lang === "ar" ? "افتكر إن سعر يوم الـ LTM 1100 في الكويت 1,200 دينار" : "Remember: LTM 1100 day rate in Kuwait is 1,200 KWD");
  const r = await page.getByTestId("tool-remember").last().innerText();
  if (!r.includes("1,200 KWD") || !r.includes(lang === "ar" ? "تراجع" : "Undo")) fail(`${tag}: remember line wrong: ${r}`);
  if (!(await page.getByTestId("tool-undo").last().isVisible())) fail(`${tag}: Undo hidden in the folded steps`);
  await shot("remember");
  await page.getByTestId("tool-undo").last().click();
  const r2 = await page.getByTestId("tool-remember").last().innerText();
  if (!r2.includes(lang === "ar" ? "اتشالت" : "Removed")) fail(`${tag}: undo didn't show: ${r2}`);
  await shot("undone");
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: chat scrolls sideways`);
  if (width === 390) await page.screenshot({ path: `${out}/tools_phone_${lang}_${scheme}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "Tools screenshots OK");
process.exit(problems ? 1 : 0);
})();
