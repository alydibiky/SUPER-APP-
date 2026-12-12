// R7 screenshots (Ali's OK 2026-12-05): the chat with the depth row, the searching card, the answer with
// "saved on this laptop", the same question again ("saved … ago" + Search again), and Settings →
// Internet (saved searches + meaning model, with the ask-first questions). English + Arabic, light + dark.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_r7.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const bad = (m) => { problems++; console.error(m); };
for (const lang of ["en", "ar"]) {
  for (const scheme of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme });
    page.on("pageerror", (e) => bad("page error: " + e.message));
    await page.addInitScript((l) => { try { localStorage.setItem("sa_lang", l); } catch {} }, lang);
    await page.goto(base);
    const q = lang === "ar" ? "إيه أحدث سعر لونش ليبهير LTM 1100 مستعمل؟" : "What is the latest price of a used Liebherr LTM 1100?";
    await page.getByTestId("type-box").fill(q);
    await page.getByTestId("type-box").press("Enter");
    await page.getByTestId("chat-screen").waitFor();
    await page.getByTestId("web-search").click(); // the card (Off: asks first)
    await page.getByTestId("web-searching").waitFor();
    await page.waitForTimeout(1300); // a few steps in
    const title = await page.getByTestId("web-searching").innerText();
    if (!/Balanced|متوازن/.test(title)) bad(`${lang}: searching title has no depth: ${title}`);
    await page.screenshot({ path: `${out}/r7_searching_${lang}_${scheme}.png` });
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
    const saved1 = await page.getByTestId("web-saved").first().innerText();
    if (!/saved on this laptop|اتسيّف على اللابتوب/.test(saved1)) bad(`${lang}: no "saved on this laptop": ${saved1}`);
    // the same question again, after picking Balanced on the depth row. (2026-12-12: this was Deep. Since R4 (Ali's A3,
    // "plan first") Deep is a fresh research with its own plan, so it rightly doesn't reuse a saved search; R6's saved
    // search is checked on Balanced. Changed in the script, said openly; the app is as Ali picked.)
    await page.getByTestId("depth-balanced").click();
    if ((await page.getByTestId("depth-balanced").getAttribute("aria-pressed")) !== "true") bad(`${lang}: Balanced not pressed`);
    await page.getByTestId("chat-input").fill(q);
    await page.getByTestId("chat-input").press("Enter");
    // internet is Off (asks first): the card comes again for this question
    await page.waitForFunction(() => document.querySelectorAll('[data-testid="web-search"]').length >= 1, null, { timeout: 8000 }).catch(() => {});
    if (await page.getByTestId("web-search").count()) await page.getByTestId("web-search").last().click();
    await page.waitForFunction(() => document.querySelectorAll('[data-testid="web-saved"]').length >= 2, null, { timeout: 15000 });
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
    if ((await page.getByTestId("depth-auto").getAttribute("aria-pressed")) !== "true") bad(`${lang}: depth did not go back to Auto`);
    const saved2 = await page.getByTestId("web-saved").last().innerText();
    if (!/saved \u2068?\d|اتسيّفت/.test(saved2)) bad(`${lang}: no "saved …": ${saved2}`);
    if (!(await page.getByTestId("web-again").count())) bad(`${lang}: no Search again`);
    // Deep (R4, Ali's A3): its plan first, then a fresh search with "Deep (your pick)"
    await page.getByTestId("depth-deep").click();
    await page.getByTestId("chat-input").fill(q);
    await page.getByTestId("chat-input").press("Enter");
    await page.waitForFunction(() => document.querySelectorAll('[data-testid="web-search"], [data-testid="plan-start"]').length >= 1, null, { timeout: 8000 }).catch(() => {});
    if (await page.getByTestId("web-search").count()) await page.getByTestId("web-search").last().click();
    await page.getByTestId("plan-start").last().click();
    await page.getByTestId("web-searching").last().waitFor();
    const t2 = await page.getByTestId("web-searching").last().innerText();
    if (!/Deep \(your pick\)|عميق \(اختيارك\)/.test(t2)) bad(`${lang}: Deep pick not shown: ${t2}`);
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
    // open "How it searched" of the first answer, to show the engines + meaning lines
    await page.locator("details.small summary").first().click();
    const wide = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
    if (wide) bad(`${lang}/${scheme}: chat scrolls sideways`);
    await page.screenshot({ path: `${out}/r7_chat_${lang}_${scheme}.png`, fullPage: true });
    // Settings → Internet (from the home screen, like the main screenshot script)
    await page.goto(base);
    await page.getByTestId("feat-settings").click();
    await page.getByTestId("set-meaning").waitFor();
    await page.getByTestId("meaning-download").click();
    await page.getByTestId("meaning-ask").waitFor();
    await page.getByTestId("saved-trash").click();
    await page.getByTestId("saved-ask").waitFor();
    const st = await page.getByTestId("settings").innerText();
    if (!/Yahoo/.test(st)) bad(`${lang}: settings doesn't say Yahoo gets the search words`);
    // R7's own Arabic lines use Eastern digits. (2026-12-12: this read the whole Settings page; since Ali's English-first
    // rule (2026-12-05) newer sections are English with Western digits, so only R7's Internet section is checked here.)
    const r7 = await page.locator('section[aria-labelledby="set-net"]').innerText();
    if (lang === "ar" && /[0-9]/.test(r7.replace(/multilingual-e5-small|Q8_0|SHA-256|TwinSunsLLC\/multilingual-e5-small-gguf|open\.er-api\.com|DuckDuckGo|Yahoo|Mojeek|Open-Meteo|MIT|Hugging Face/g, ""))) bad(`settings ar: Western digit`);
    await page.screenshot({ path: `${out}/r7_settings_${lang}_${scheme}.png`, fullPage: true });
    await page.close();
  }
}
await browser.close();
if (problems) { console.error(`${problems} problem(s)`); process.exit(1); }
console.log("R7 screenshots OK");
})();
