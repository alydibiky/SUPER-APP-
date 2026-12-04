// Screenshots of the screens in a normal browser (preview status, no engine) for docs and checks:
// English + Arabic, light + dark, desktop size. Usage: npm run dev (port 1420), then npm run shot.
// Uses the Playwright that is already installed on the machine (not added to the app).
const { chromium } = require("playwright");

(async () => {

const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
for (const lang of ["en", "ar"]) {
  for (const scheme of ["light", "dark"]) {
    for (const engine of ["ready", "gave_up"]) {
      const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 2, colorScheme: scheme });
      page.on("pageerror", (e) => { problems++; console.error("page error:", e.message); });
      await page.addInitScript((l) => { try { localStorage.setItem("sa_lang", l); } catch {} }, lang);
      await page.goto(`${base}?engine=${engine}`);
      await page.getByTestId("engine-card").waitFor();
      await page.waitForTimeout(400);
      // Nothing may stick out sideways (a common right-to-left bug).
      const wide = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
      if (wide) { problems++; console.error(`${lang}/${scheme}: page scrolls sideways`); }
      const dir = await page.evaluate(() => document.documentElement.dir);
      if (dir !== (lang === "ar" ? "rtl" : "ltr")) { problems++; console.error(`${lang}: dir is ${dir}`); }
      await page.screenshot({ path: `${out}/step1_${lang}_${scheme}_${engine}.png` });
      await page.close();
    }
  }
}
// The Models screen (preview: real model list, example states).
for (const lang of ["en", "ar"]) {
  for (const scheme of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 2, colorScheme: scheme });
    page.on("pageerror", (e) => { problems++; console.error("page error:", e.message); });
    await page.addInitScript((l) => { try { localStorage.setItem("sa_lang", l); } catch {} }, lang);
    await page.goto(base);
    await page.getByTestId("feat-models").click();
    await page.getByTestId("models-screen").waitFor();
    await page.waitForTimeout(400);
    const wide = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
    if (wide) { problems++; console.error(`models ${lang}/${scheme}: page scrolls sideways`); }
    // Arabic screens: no Western digit outside model names, licences and SHA-256.
    if (lang === "ar") {
      const txt = await page.getByTestId("models-screen").innerText();
      // model names (from the real list) keep their own digits, so they are taken out first
      const names = require("../../engine/catalog/team_p.json").models.flatMap((m) => [m.name, m.licence]);
      let rest = txt;
      for (const n of names.sort((a, b) => b.length - a.length)) rest = rest.split(n).join("");
      rest = rest.replace(/SHA-256/g, "");
      if (/[0-9]/.test(rest)) { problems++; console.error(`models ar: Western digit in: ${rest.match(/.{0,20}[0-9].{0,20}/)[0]}`); }
    }
    await page.screenshot({ path: `${out}/models_${lang}_${scheme}.png`, fullPage: true });
    await page.close();
  }
}
// The Chat (preview: an example answer, word by word, marked as a preview).
for (const lang of ["en", "ar"]) {
  for (const scheme of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 2, colorScheme: scheme });
    page.on("pageerror", (e) => { problems++; console.error("page error:", e.message); });
    await page.addInitScript((l) => { try { localStorage.setItem("sa_lang", l); } catch {} }, lang);
    await page.goto(base);
    // typed in the box on the home screen → goes to the Chat
    await page.getByTestId("type-box").fill(lang === "ar" ? "عايز اعرف ازاي الونش بيشتغل" : "How does a crane's outrigger work?");
    await page.getByTestId("type-box").press("Enter");
    await page.getByTestId("chat-screen").waitFor();
    // the answer started (Stop shows), then finished (Stop is gone)
    await page.getByTestId("chat-stop").waitFor({ timeout: 10000 });
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 10000 });
    const meta = await page.getByTestId("chat-meta").first().innerText();
    if (!meta.trim()) { problems++; console.error(`chat ${lang}: no meta line`); }
    await page.getByTestId("chat-input").fill(lang === "ar" ? "وكمان ايه اللي ممكن يبوظ؟" : "And what can go wrong?");
    await page.getByTestId("chat-input").press("Enter");
    await page.getByTestId("chat-stop").click(); // Stop mid-answer
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 10000 });
    const turns = await page.locator(".turn").count();
    if (turns !== 2) { problems++; console.error(`chat ${lang}: ${turns} turns, wanted 2`); }
    const wide = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
    if (wide) { problems++; console.error(`chat ${lang}/${scheme}: page scrolls sideways`); }
    await page.screenshot({ path: `${out}/chat_${lang}_${scheme}.png` });
    // Saved chats: the first chat is listed; a second chat after "+ New chat"; switching back brings it all back.
    const rows = () => page.getByTestId("chat-list").locator(".chatrow");
    if (await rows().count() !== 1) { problems++; console.error(`chat ${lang}: ${await rows().count()} saved chats, wanted 1`); }
    await page.getByTestId("chat-new").click();
    try { await page.waitForFunction(() => document.querySelectorAll(".turn").length === 0, null, { timeout: 3000 }); }
    catch { problems++; console.error(`chat ${lang}: new chat not empty (${await page.locator(".turn").count()} turns)`); }
    await page.getByTestId("chat-input").fill(lang === "ar" ? "اشرحلي السلندرات الهيدروليك" : "Explain hydraulic cylinders");
    await page.getByTestId("chat-input").press("Enter");
    await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 10000 });
    if (await rows().count() !== 2) { problems++; console.error(`chat ${lang}: ${await rows().count()} saved chats, wanted 2`); }
    await page.screenshot({ path: `${out}/chats_${lang}_${scheme}.png` });
    await rows().nth(1).locator(".feat").click(); // the older chat
    await page.waitForFunction(() => document.querySelectorAll(".turn").length === 2);
    // search: only the chat that holds the word
    await page.getByTestId("chat-search").fill(lang === "ar" ? "السلندرات" : "hydraulic");
    await page.waitForFunction(() => document.querySelectorAll("[data-testid=chat-list] .chatrow").length === 1);
    await page.getByTestId("chat-search").fill("");
    await page.waitForFunction(() => document.querySelectorAll("[data-testid=chat-list] .chatrow").length === 2);
    // moving to the trash asks first
    await rows().nth(0).locator(".bin").click();
    await page.getByRole("alertdialog").waitFor();
    await page.screenshot({ path: `${out}/chats_trash_${lang}_${scheme}.png` });
    await page.getByTestId("chat-trash-yes").click();
    await page.waitForFunction(() => document.querySelectorAll("[data-testid=chat-list] .chatrow").length === 1);
    const wide2 = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
    if (wide2) { problems++; console.error(`chats ${lang}/${scheme}: page scrolls sideways`); }
    await page.close();
  }
}
await browser.close();
console.log(problems === 0 ? "screens OK" : `${problems} problem(s)`);
process.exit(problems === 0 ? 0 : 1);
})();
