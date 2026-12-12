// LC3 website actions: in the chat, steps that send on one of Ali's sites show "On <site>: send?" with the exact steps
// and Allow once; Yes runs them once. English, light + dark, 1280 and 390.
// Usage: npm run dev, then SHOT_URL=… SHOT_DIR=… NODE_PATH=$(npm root -g) node scripts/shot_site_act.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const p = await browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: 1, colorScheme: scheme });
  p.on("pageerror", (e) => fail("page error: " + e.message));
  await p.addInitScript((s) => { try { localStorage.setItem("sa_theme", s); localStorage.setItem("sa_lang", "en"); } catch {} }, scheme);
  await p.goto(base);
  await p.getByTestId("type-box").fill("On the supplier portal, request 2 of part A-77/2");
  await p.getByTestId("type-box").press("Enter");
  await p.getByTestId("site-ask").waitFor({ timeout: 10000 });
  const a = await p.getByTestId("site-ask").innerText();
  for (const want of ["On Spare-parts supplier portal: send?", "4. click “Request a quote”", "never pays and never types passwords", "Allow once"]) if (!a.includes(want)) fail(`${tag}: card lacks ${want}: ${a}`);
  const sx = await p.evaluate(() => document.documentElement.scrollWidth > innerWidth);
  if (sx) fail(`${tag}: sideways scroll`);
  await p.getByTestId("site-ask").scrollIntoViewIfNeeded();
  await p.locator(".turn").last().screenshot({ path: `${out}/site_act_${tag}.png` });
  await p.getByTestId("site-ask-yes").click();
  await p.waitForFunction(() => document.body.innerText.includes("ref RQ-55"), null, { timeout: 15000 });
  await p.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "site action screenshots OK");
process.exit(problems ? 1 : 0);
})();
