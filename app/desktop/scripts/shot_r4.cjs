// R4 screens (U1–U11): the Deep plan card, then the report with ✓✓, dates, reliability "Why?", warnings
// and copies. English + Arabic, light + dark. Usage: npm run dev (port 1420), then
// NODE_PATH=$(npm root -g) node scripts/shot_r4.cjs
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
    await page.getByTestId("type-box").fill(lang === "ar" ? "مرحبا" : "Hello");
    await page.getByTestId("type-box").press("Enter");
    await page.getByTestId("chat-screen").waitFor();
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 10000 });
    // U2: Deep → the plan card; nothing is searched before Start
    await page.getByTestId("depth-deep").click();
    await page.getByTestId("chat-input").fill(lang === "ar" ? "عايز تقرير عن ونش ليبهير LTM 1100-4.2 مستعمل" : "I want a report on a used Liebherr LTM 1100-4.2");
    await page.getByTestId("chat-input").press("Enter");
    await page.getByTestId("deep-plan").waitFor();
    if (await page.getByTestId("web-searching").count()) fail(`${lang}: searched before Start`);
    await page.getByTestId("plan-on-3").uncheck();
    await page.getByTestId("plan-add").click();
    await page.getByTestId("plan-text-4").fill(lang === "ar" ? "سعر قطع الغيار في مصر" : "spare parts prices in Egypt");
    if ((await page.locator("[data-testid=deep-plan] input[type=checkbox]").count()) !== 5) fail(`${lang}: add didn't add a line`);
    await page.waitForTimeout(300);
    await page.getByTestId("deep-plan").screenshot({ path: `${out}/r4_plan_${lang}_${scheme}.png` });
    await page.getByTestId("plan-start").click();
    await page.getByTestId("web-searching").waitFor();
    await page.locator("[data-testid=web-searching] .steps li").nth(3).waitFor({ timeout: 10000 });
    const searched = await page.getByTestId("web-searching").innerText();
    if (/shipping|شحن/.test(searched)) fail(`${lang}: an unticked line was searched`);
    if (!/spare parts|قطع الغيار/.test(searched)) fail(`${lang}: the added line wasn't searched`);
    await page.getByTestId("report-head").waitFor({ timeout: 15000 });
    await page.getByTestId("web-warnings").waitFor();
    const all = await page.getByTestId("chat-screen").innerText();
    for (const want of lang === "ar" ? ["تقرير بحث", "✓✓", "منقولة من", "الثقة: عالية", "بتاريخ", "قديم", "لحد", "LTM1100-5.2", "احفظ PDF"]
                                     : ["Research report", "✓✓", "copy of [2]", "Reliability: high", "dated", "old", "up to", "LTM1100-5.2", "Save as PDF"]) {
      if (!all.includes(want)) fail(`${lang}/${scheme}: missing "${want}"`);
    }
    // U5: open "Why?" on the forum source
    await page.getByTestId("source-why").nth(4).locator("summary").click();
    if ((await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth))) fail(`${lang}/${scheme}: scrolls sideways`);
    if ((await page.evaluate(() => document.documentElement.dir)) !== (lang === "ar" ? "rtl" : "ltr")) fail(`${lang}: wrong direction`);
    await page.waitForTimeout(300);
    await page.locator(".turn.report").last().screenshot({ path: `${out}/r4_report_${lang}_${scheme}.png` });
    await page.close();
  }
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "R4 screenshots OK");
process.exit(problems ? 1 : 0);
})();
