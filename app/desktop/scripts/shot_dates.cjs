// Hijri date screens (U1–U7, Ali's OK 2026-12-05): his own examples from the approved page. Today's date from the
// web (two sites, the Saudi table's 25, the months the button moves), the button; offline; 1 Ramadan 1448;
// Eid al-Fitr; Egypt's holidays 2027; working days in March 2027; Settings → Dates. English + Arabic, light + dark.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_dates.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const noWestern = (lang, where, text) => { if (lang === "ar" && /[0-9]/.test(text.replace(/dar-alifta\.org|ahram\.org\.eg/g, ""))) fail(`${where}: Western digit in Arabic: ${text.match(/.{0,20}[0-9].{0,20}/)?.[0]}`); };
for (const lang of ["en", "ar"]) {
  for (const scheme of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme });
    page.on("pageerror", (e) => fail("page error: " + e.message));
    await page.addInitScript((l) => { try { localStorage.setItem("sa_lang", l); } catch {} }, lang);
    await page.goto(base);
    const first = async (text) => { await page.getByTestId("type-box").fill(text); await page.getByTestId("type-box").press("Enter"); };
    const ask = async (text) => {
      await page.getByTestId("chat-input").fill(text);
      await page.getByTestId("chat-input").press("Enter");
      await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 10000 });
    };
    const shot = async (name) => { await page.waitForTimeout(200); await page.locator(".turn").last().screenshot({ path: `${out}/dates_${name}_${lang}_${scheme}.png` }); };
    const card = async () => { const t = await page.getByTestId("date-card").last().innerText(); noWestern(lang, "card", t); return t; };
    // U1: Internet Off → asks first, with the one fixed line it would send
    await first(lang === "ar" ? "النهارده كام هجري؟" : "What's the Hijri date today?");
    await page.getByTestId("web-ask").waitFor({ timeout: 10000 });
    if (!(await page.getByTestId("web-ask").innerText()).includes("التاريخ الهجري اليوم في مصر")) fail(`${lang}: the search line isn't shown before asking`);
    await shot("ask");
    // yes → Egypt's date from two sites; the Saudi table's 25; the button lists the months it moves
    await page.getByTestId("web-search").click();
    await page.getByTestId("date-card").waitFor();
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 10000 });
    let c = await card();
    for (const want of lang === "ar" ? ["٢٤ جمادى الآخرة ١٤٤٨ هـ", "السبت ٥ ديسمبر ٢٠٢٦", "موقعين", "٢٥ جمادى الآخرة", "جمادى الأولى ١٤٤٨", "dar-alifta.org"]
                                     : ["24 Jumada al-Akhirah 1448 AH", "Saturday 5 Dec 2026", "two sites", "25 Jumada al-Akhirah", "Jumada al-Ula 1448", "dar-alifta.org"]) {
      if (!c.includes(want)) fail(`${lang}/${scheme}: today card misses "${want}"`);
    }
    if ((await page.locator(".turn").last().innerText()).includes("(preview)") || (await page.locator(".turn").last().innerText()).includes("(معاينة)")) fail(`${lang}: the plain line shows under the card`);
    await shot("web");
    await page.getByTestId("date-use-egypt").click();
    await page.getByTestId("date-used").waitFor();
    await shot("used");
    // after the button the laptop agrees: no difference line, no button
    await ask(lang === "ar" ? "النهارده كام هجري؟" : "What's the Hijri date today?");
    await page.getByTestId("web-search").click();
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 10000 });
    if (await page.getByTestId("date-differs").count() > 0 && await page.locator(".turn").last().getByTestId("date-differs").count() > 0) fail(`${lang}: still differs after the fix`);
    // "Answer without internet" → the laptop, with "Egypt announced"
    await ask(lang === "ar" ? "النهارده كام هجري؟" : "What's the Hijri date today?");
    await page.getByTestId("web-no").click();
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 10000 });
    c = await card();
    if (!c.includes(lang === "ar" ? "٢٤ جمادى الآخرة" : "24 Jumada al-Akhirah") || !c.includes(lang === "ar" ? "مصر أعلنت" : "Egypt announced")) fail(`${lang}: laptop after the fix: ${c}`);
    await shot("laptop");
    // U2: 1 Ramadan 1448 and Eid al-Fitr
    await ask(lang === "ar" ? "أول رمضان ١٤٤٨ إمتى؟" : "When is 1 Ramadan 1448?");
    c = await card();
    if (!c.includes(lang === "ar" ? "الاتنين ٨ فبراير ٢٠٢٧" : "Monday 8 Feb 2027") || !c.includes(lang === "ar" ? "٦٥" : "65")) fail(`${lang}: Ramadan card: ${c}`);
    await shot("ramadan");
    await ask(lang === "ar" ? "والعيد الصغير؟" : "And Eid al-Fitr?");
    c = await card();
    if (!c.includes(lang === "ar" ? "التلات ٩ مارس ٢٠٢٧" : "Tuesday 9 Mar 2027")) fail(`${lang}: Eid card: ${c}`);
    // U4: holidays 2027 (17 days, 13 rows)
    await ask(lang === "ar" ? "إجازات مصر ٢٠٢٧" : "Egypt's holidays in 2027");
    const rows = await page.getByTestId("date-holidays").last().locator("tbody tr").count();
    if (rows !== 13) fail(`${lang}: ${rows} holiday rows, want 13`);
    noWestern(lang, "holidays", await page.getByTestId("date-holidays").last().innerText());
    await shot("holidays");
    // U5: working days in March 2027: 20, the button gives 23, "Show the days" lists Eid
    await ask(lang === "ar" ? "كام يوم شغل في مارس ٢٠٢٧؟" : "How many working days in March 2027?");
    c = await card();
    if (!c.includes(lang === "ar" ? "٢٠ يوم شغل" : "20 working days") || !c.includes(lang === "ar" ? "٢٣ − ٣ = ٢٠" : "23 − 3 = 20")) fail(`${lang}: working card: ${c}`);
    await page.getByTestId("date-days").last().click();
    await shot("working");
    await page.getByTestId("date-without").last().click();
    if (!(await card()).includes(lang === "ar" ? "٢٣ يوم شغل" : "23 working days")) fail(`${lang}: "Without holidays" didn't give 23`);
    if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${lang}/${scheme}: scrolls sideways`);
    if ((await page.evaluate(() => document.documentElement.dir)) !== (lang === "ar" ? "rtl" : "ltr")) fail(`${lang}: wrong direction`);
    // U3 + U6: Settings → Dates (a fresh page: nothing fixed yet)
    await page.goto(base);
    await page.getByTestId("feat-settings").click();
    await page.getByTestId("set-dates").waitFor();
    const sd = page.getByTestId("set-dates");
    if ((await page.getByTestId("hijri-line").getAttribute("aria-checked")) !== "false") fail(`${lang}: the Hijri line isn't off at the start`);
    // Jumada al-Akhirah 1 day later: asks first, naming the 3 other months
    await page.getByTestId("fix-1448-6-1").click();
    await page.getByTestId("fix-ask").waitFor();
    const askText = await page.getByTestId("fix-ask").innerText();
    for (const m of lang === "ar" ? ["جمادى الأولى", "ربيع الآخر", "رجب"] : ["Jumada al-Ula", "Rabi al-Akhir", "Rajab"]) if (!askText.includes(m)) fail(`${lang}: the question doesn't name ${m}`);
    await sd.screenshot({ path: `${out}/dates_settings_ask_${lang}_${scheme}.png` });
    await page.getByTestId("fix-yes").click();
    await page.getByTestId("fix-ask").waitFor({ state: "detached" });
    const after = await page.getByTestId("dates-mine").innerText();
    if (!after.includes(lang === "ar" ? "٢٤ جمادى الآخرة" : "24 Jumada al-Akhirah")) fail(`${lang}: Settings doesn't show the fix's effect: ${after}`);
    await page.getByTestId("hijri-line").click();
    if ((await page.getByTestId("hijri-line").getAttribute("aria-checked")) !== "true") fail(`${lang}: the Hijri line didn't turn on`);
    noWestern(lang, "settings", await sd.innerText());
    await sd.screenshot({ path: `${out}/dates_settings_${lang}_${scheme}.png` });
    await page.close();
  }
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "Date screenshots OK");
process.exit(problems ? 1 : 0);
})();
