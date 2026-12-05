// Money screens (U1–U6, Ali's OK 2026-12-05): Ali's own example "1.500 يورو" → the card with
// "I read … · Change", ✓✓, the computation; Change → 1.5; "دينار" alone → asked with buttons;
// through the US dollar step by step. English + Arabic, light + dark.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_money.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const lang of ["en", "ar"]) {
  for (const scheme of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme });
    page.on("pageerror", (e) => fail("page error: " + e.message));
    await page.addInitScript((l) => { try { localStorage.setItem("sa_lang", l); } catch {} }, lang);
    await page.goto(base);
    const ask = async (text) => {
      await page.getByTestId("chat-input").fill(text);
      await page.getByTestId("chat-input").press("Enter");
      await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 10000 });
    };
    await page.getByTestId("type-box").fill(lang === "ar" ? "قطعة الغيار بـ 1.500 يورو، يعني كام جنيه؟" : "The spare part is 1.500 euro, how much in pounds?");
    await page.getByTestId("type-box").press("Enter");
    await page.getByTestId("money-card").waitFor({ timeout: 10000 });
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 10000 });
    const card = await page.getByTestId("money-card").last().innerText();
    for (const want of lang === "ar" ? ["١٬٥٠٠٫٠٠ يورو = ٧٨٬٩٦٧٫٩٣ جنيه", "1.500", "✓✓", "محسوب بالكود", "٥٢٫٦٤٥٢٨٤", "غيّر", "في البنك", "٧٨٬٨٢٥٫٠٠"]
                                     : ["1,500.00 EUR = 78,967.93 EGP", "1.500", "✓✓", "Computed by code", "52.645284", "Change", "At the bank", "78,825.00"]) {
      if (!card.includes(want)) fail(`${lang}/${scheme}: card misses "${want}"`);
    }
    // the plain answer line is hidden under the card: the result shows only in the card's result and maths lines
    const n = (await page.getByTestId("chat-screen").innerText()).split(lang === "ar" ? "٧٨٬٩٦٧٫٩٣" : "78,967.93").length - 1;
    if (n !== 2) fail(`${lang}/${scheme}: the result shows ${n} times, want 2`);
    await page.waitForTimeout(200);
    await page.locator(".turn").last().screenshot({ path: `${out}/money_card_${lang}_${scheme}.png` });
    // Change → 1.5 euro (Ali's pick, no model)
    await page.getByTestId("money-change-0").click();
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 10000 });
    const c2 = await page.getByTestId("money-card").last().innerText();
    if (!c2.includes(lang === "ar" ? "١٫٥٠ يورو = ٧٨٫٩٧ جنيه" : "1.50 EUR = 78.97 EGP")) fail(`${lang}/${scheme}: Change didn't give 1.5: ${c2}`);
    if ((await page.locator(".turn").count()) !== 1) fail(`${lang}: Change made a second turn`);
    // "دينار" alone → asked, with buttons
    await ask("1500 دينار يعني كام جنيه؟");
    await page.getByTestId("money-ask").waitFor();
    await page.waitForTimeout(200);
    await page.locator(".turn").last().screenshot({ path: `${out}/money_ask_${lang}_${scheme}.png` });
    // through the US dollar, step by step
    await ask(lang === "ar" ? "١٠٠ يورو بكام ريال سعودي؟" : "100 euro in Saudi riyal?");
    await page.getByTestId("money-steps").waitFor();
    if (!(await page.getByTestId("money-maths").last().innerText()).includes("÷")) fail(`${lang}: no ÷ step`);
    await page.waitForTimeout(200);
    await page.locator(".turn").last().screenshot({ path: `${out}/money_via_${lang}_${scheme}.png` });
    if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${lang}/${scheme}: scrolls sideways`);
    if ((await page.evaluate(() => document.documentElement.dir)) !== (lang === "ar" ? "rtl" : "ltr")) fail(`${lang}: wrong direction`);
    await page.close();
  }
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "Money screenshots OK");
process.exit(problems ? 1 : 0);
})();
