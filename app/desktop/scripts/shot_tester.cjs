// T1 screenshots (Ali's OK 2026-12-05): Settings → Tester in the Tester build. With a key: Get newest
// screens → found → Use → Back; without a key: the one-time steps + paste box. The normal build must
// not show the section at all. English + Arabic, light + dark.
// Usage: npx vite --port 1420 --strictPort &, then NODE_PATH=$(npm root -g) node scripts/shot_tester.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const bad = (m) => { problems++; console.error(m); };
// the normal build: no tester section
{
  const page = await browser.newPage();
  await page.goto(base);
  await page.getByTestId("feat-settings").click();
  await page.getByTestId("settings").waitFor();
  await page.waitForTimeout(300);
  if (await page.getByTestId("tester").count()) bad("normal build shows the tester section");
  await page.close();
}
for (const lang of ["en", "ar"]) {
  for (const scheme of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme });
    page.on("pageerror", (e) => bad("page error: " + e.message));
    await page.addInitScript((l) => { try { localStorage.setItem("sa_lang", l); localStorage.setItem("sa_preview_tester", "1"); } catch {} }, lang);
    await page.goto(base);
    await page.getByTestId("feat-settings").click();
    const sec = page.getByTestId("tester");
    await sec.waitFor();
    const now1 = await page.getByTestId("tester-now").innerText();
    if (!/inside this installer|اللي جوه نسخة التثبيت/.test(now1)) bad(`${lang}: start line: ${now1}`);
    await page.getByTestId("tester-get").click();
    await page.getByTestId("tester-found").waitFor();
    const f = await page.getByTestId("tester-found").innerText();
    if (!/a91f0c2/.test(f) || !(lang === "ar" ? /٣٩/ : /39/).test(f)) bad(`${lang}: found line: ${f}`);
    if (lang === "ar" && /[0-9]/.test(f.replace(/a91f0c2/g, ""))) bad(`${lang}: Western digit in the found line: ${f}`);
    await sec.scrollIntoViewIfNeeded();
    await page.screenshot({ path: `${out}/tester_found_${lang}_${scheme}.png`, fullPage: true });
    await page.getByTestId("tester-use").click();
    await page.getByTestId("tester-back").waitFor();
    // the real app reloads here; the preview shows the line it would show after reloading
    await page.getByTestId("tester-back").click();
    await page.getByTestId("tester-back").waitFor({ state: "detached" });
    // remove the key (asks first) → the one-time steps and the paste box
    await page.getByTestId("tester-key-remove").click();
    await page.getByTestId("tester-key-ask").waitFor();
    await page.getByTestId("tester-key-yes").click();
    await page.getByTestId("tester-nokey").waitFor();
    if (!(await page.getByTestId("tester-get").isDisabled())) bad(`${lang}: Get is not off without a key`);
    await page.getByTestId("tester-key-input").fill("short");
    if (!(await page.getByTestId("tester-key-save").isDisabled())) bad(`${lang}: Save is on for a short key`);
    await page.getByTestId("tester-key-input").fill("github_pat_11AAAAAAAAAAAAAAAAAAAAAA");
    if ((await page.getByTestId("tester-key-input").getAttribute("type")) !== "password") bad(`${lang}: key shown in clear`);
    const wide = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
    if (wide) bad(`${lang}/${scheme}: scrolls sideways`);
    await page.screenshot({ path: `${out}/tester_nokey_${lang}_${scheme}.png`, fullPage: true });
    await page.getByTestId("tester-key-save").click();
    await page.getByTestId("tester-key").waitFor();
    await page.close();
  }
}
await browser.close();
if (problems) { console.error(`${problems} problem(s)`); process.exit(1); }
console.log("Tester screenshots OK");
})();
