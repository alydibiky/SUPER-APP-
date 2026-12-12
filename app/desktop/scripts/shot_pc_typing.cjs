// PC2/LC4 typing into other apps: the plan (open Notepad, type a note, Ctrl+S, open WhatsApp, type, Enter) with the
// first-time app questions; Enter says it asks on its own. Light/dark, 1280/390.
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 2 : 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-pc").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("pc-say").fill("write the Sokhna note in Notepad and save it, then tell the crew on WhatsApp");
  await page.getByTestId("pc-plan").click();
  await page.getByTestId("pc-steps").waitFor();
  const st = (await page.getByTestId("pc-steps").innerText()).replace(/\s+/g, " ");
  for (const w of ["Open the app Notepad", "Type “Sokhna lift 14 Dec: 2 × 100 t crawler, crew at 07:00” in Notepad", "Press Ctrl+S in Notepad",
    "Type “We arrive at Sokhna at 07:00 on 14 Dec.” in WhatsApp", "Press Enter in WhatsApp (this can send: it asks you first)"]) if (!st.includes(w)) fail(`${tag}: misses ${w}`);
  if ((await page.getByTestId("pc-need-item").count()) !== 2) fail(`${tag}: both apps asked the first time`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("pc").screenshot({ path: `${out}/pc_typing_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "all checks passed");
process.exit(problems ? 1 : 0);
})();
