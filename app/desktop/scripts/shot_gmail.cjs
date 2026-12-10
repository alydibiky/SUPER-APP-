// GG2 (Ali's OK 2026-12-10): Settings → Connections → Gmail → Connect opens the 6-step guide; each step has its
// drawing with the button circled, Open in browser and I did it; step 6 takes the Client ID and secret (a wrong
// one is refused with words); then Connect (reading only) → the card says reading only. Light/dark, 1280/390.
// Usage: npx vite (port 1420), then node scripts/shot_gmail.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/\s+/g, " ").trim();
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base + "?conn=empty");
  await page.getByTestId("feat-settings").click();
  const sec = page.getByTestId("set-conn");
  await sec.waitFor();
  await page.setViewportSize({ width, height: 900 });
  await page.waitForTimeout(500);
  await page.getByTestId("cn-connect-gmail").click();
  const g = page.getByTestId("gm-guide");
  await g.waitFor();
  await g.scrollIntoViewIfNeeded();
  if (!clean(await g.innerText()).includes("Step 1 of 6")) fail(`${tag}: not on step 1`);
  if ((await page.locator('[data-testid^="gm-step-"]').count()) !== 6) fail(`${tag}: not 6 steps`);
  if (!(await page.getByTestId("gm-pic").count())) fail(`${tag}: no picture`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("set-conn").locator('[data-testid="cn-card-gmail"]').screenshot({ path: `${out}/gmail_guide_step1_${tag}.png` });
  for (let i = 0; i < 5; i++) await page.getByTestId("gm-did").click();
  if (!clean(await g.innerText()).includes("Step 6 of 6")) fail(`${tag}: not on step 6`);
  await page.getByTestId("gm-id").fill("1234-abc");
  await page.getByTestId("gm-secret").fill("GOCSPX-x");
  await page.getByTestId("gm-save").click();
  if (!clean(await page.getByTestId("gm-msg").innerText()).includes("doesn't look right")) fail(`${tag}: wrong id accepted`);
  await page.getByTestId("gm-id").fill("1234-abc.apps.googleusercontent.com");
  await page.getByTestId("gm-secret").fill("GOCSPX-x");
  await page.getByTestId("gm-save").click();
  await page.getByTestId("gm-connect").waitFor();
  const box = clean(await page.getByTestId("gm-connect-box").innerText());
  if (!box.includes("Google hasn't verified this app") || !box.includes("Advanced → Go to Super App")) fail(`${tag}: warning missing ${box}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways at step 6`);
  await page.locator('[data-testid="cn-card-gmail"]').screenshot({ path: `${out}/gmail_guide_step6_${tag}.png` });
  await page.getByTestId("gm-connect").click();
  await page.getByTestId("cn-note-gmail").waitFor();
  const card = clean(await page.getByTestId("cn-card-gmail").innerText());
  if (!card.includes("reading only") || !card.includes("Gmail is connected")) fail(`${tag}: after connect ${card}`);
  await page.locator('[data-testid="cn-card-gmail"]').screenshot({ path: `${out}/gmail_connected_${tag}.png` });
  await page.close();
}
await browser.close();
if (problems) { console.error(problems + " problem(s)"); process.exit(1); }
console.log("Gmail guide screenshots OK");
})();
