// Skills screens (K-U1–U5, Ali's picks 2026-12-05 "exactly like Claude"): the Skills screen, Upload →
// added, the same again → "Replace?", Remove → asked first; Create with AI → the skill creator in the
// chat with "📖 Reading skill" and "Save to my skills"; a quote → the skill and its file being read.
// English + Arabic, light + dark, 1280 px and 390 px.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_skills.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const MD = "---\nname: invoice-ar\ndescription: Arabic invoice for crane work. فاتورة.\n---\n1. Ask for the client.\n";
for (const width of [1280, 390]) for (const lang of ["en", "ar"]) for (const scheme of ["light", "dark"]) {
  const tag = `${lang}_${scheme}${width === 390 ? "_390" : ""}`;
  // the desktop window hides its side list below 760 px (the phone app is Phase 3): open at full width, then narrow it
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((l) => { try { localStorage.setItem("sa_lang", l); } catch {} }, lang);
  await page.goto(base);
  await page.getByTestId("feat-skills").click();
  await page.getByTestId("skills").waitFor();
  await page.setViewportSize({ width, height: 900 });
  const all = await page.getByTestId("skills").innerText();
  for (const w of ["skill-creator", "crane-quotation", lang === "ar" ? "مهاراتك" : "Your skills", lang === "ar" ? "جاهزة مع التطبيق" : "Built-in"]) if (!all.includes(w)) fail(`${tag}: skills screen misses ${w}`);
  await page.getByTestId("skill-show-crane-quotation").click();
  await page.getByTestId("skill-body-crane-quotation").waitFor();
  if (width === 1280) await page.getByTestId("skills").screenshot({ path: `${out}/skills_screen_${tag}.png` });
  // switch off and on
  await page.getByTestId("skill-on-crane-quotation").click();
  if ((await page.getByTestId("skill-on-crane-quotation").getAttribute("aria-checked")) !== "false") fail(`${tag}: switch didn't turn off`);
  await page.getByTestId("skill-on-crane-quotation").click();
  // upload, then the same again → asked
  const file = { name: "SKILL.md", mimeType: "text/markdown", buffer: Buffer.from(MD) };
  await page.getByTestId("skill-file").setInputFiles(file);
  await page.getByTestId("skills-ok").waitFor();
  await page.getByTestId("skill-invoice-ar").waitFor();
  await page.getByTestId("skill-file").setInputFiles(file);
  await page.getByTestId("skill-replace-ask").waitFor();
  if (width === 1280) await page.getByTestId("skills").screenshot({ path: `${out}/skills_replace_${tag}.png` });
  await page.getByTestId("skill-replace-yes").click();
  await page.getByTestId("skill-replace-ask").waitFor({ state: "detached" });
  // a broken file → refused in words
  await page.getByTestId("skill-file").setInputFiles({ name: "SKILL.md", mimeType: "text/markdown", buffer: Buffer.from("no header") });
  await page.getByTestId("skills-err").waitFor();
  // remove → asked first
  await page.getByTestId("skill-remove-invoice-ar").click();
  await page.getByTestId("skill-remove-ask").waitFor();
  await page.getByTestId("skill-remove-yes").click();
  await page.getByTestId("skill-invoice-ar").waitFor({ state: "detached" });
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: skills screen scrolls sideways`);
  // Create with AI → the chat, the creator's steps and Save
  await page.getByTestId("skill-create").click();
  await page.getByTestId("skill-made").waitFor({ timeout: 15000 });
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const steps = await page.getByTestId("skill-steps").last().innerText();
  if (!steps.includes("skill-creator")) fail(`${tag}: no creator step: ${steps}`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/skills_creator_${tag}.png` });
  await page.getByTestId("skill-made-save").click();
  await page.getByTestId("skill-made-saved").waitFor();
  // a quote → the skill and its file are read
  await page.getByTestId("chat-input").fill(lang === "ar" ? "عرض سعر ونش ٥٠ طن ٣ أيام القاهرة" : "Quote for a 50 t crane, 3 days, Cairo");
  await page.getByTestId("chat-input").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const s2 = await page.getByTestId("skill-steps").last().innerText();
  if (!s2.includes("crane-quotation") || !s2.includes("reference/rates.md")) fail(`${tag}: quote steps wrong: ${s2}`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/skills_quote_${tag}.png` });
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: chat scrolls sideways`);
  // the saved skill is on the Skills screen
  if (width === 390) await page.screenshot({ path: `${out}/skills_phone_${lang}_${scheme}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "Skills screenshots OK");
process.exit(problems ? 1 : 0);
})();
