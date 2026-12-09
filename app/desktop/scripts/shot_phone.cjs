// Settings → Phone link (U1, U3, U4, Ali's OK 2026-12-08): off → Turn on → ready → Pair a phone → QR + code →
// the phone asks with 4 emojis → Allow → paired list (+ the status bar's way, U4) → Remove… asks first. Light + dark, 1280 and 390 wide.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_phone.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); } catch {} });
  await page.goto(base);
  await page.getByTestId("feat-settings").click();
  const sec = page.getByTestId("set-phone");
  await sec.waitFor();
  // the narrow check: open Settings at full size, then make the window phone-wide
  await page.setViewportSize({ width, height: 900 });
  const shot = async (name) => { await page.waitForTimeout(150); await sec.screenshot({ path: `${out}/phone_${name}_${scheme}_${width}.png` }); };
  const wide = async (where) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${width}/${scheme} ${where}: scrolls sideways`); };
  if (!(await sec.innerText()).includes("Phone link is off")) fail("off line missing");
  await shot("off");
  await page.getByTestId("phone-turn-on").click();
  await page.getByTestId("phone-ready").waitFor();
  if (!(await page.getByTestId("phone-ready").innerText()).includes("Wi-Fi at home, tunnel away")) fail("ready line");
  await page.getByTestId("phone-win").locator("summary").click();
  if (!(await page.getByTestId("phone-win").innerText()).includes("Private networks")) fail("Windows steps");
  await shot("ready");
  await page.getByTestId("phone-pair").click();
  await page.getByTestId("phone-qr").waitFor();
  if ((await page.getByTestId("phone-code").innerText()).trim() !== "482 913") fail("code");
  if (!/New code in \d+ s/.test(await page.getByTestId("phone-code-left").innerText())) fail("countdown");
  await shot("pair");
  await wide("pair");
  await page.getByTestId("phone-asking").waitFor({ timeout: 5000 });
  if ((await page.getByTestId("phone-emojis").innerText()).replace(/\s+/g, " ").trim() !== "🐪 ⚓ 🌙 🔑") fail("emojis: " + await page.getByTestId("phone-emojis").innerText());
  if (!(await page.getByTestId("phone-asking").innerText()).includes("Ali's Honor wants to connect")) fail("asking line");
  if (await page.getByTestId("phone-device").count() !== 0) fail("paired before Allow");
  await shot("ask");
  await wide("ask");
  await page.getByTestId("phone-allow").click();
  await page.getByTestId("phone-device").waitFor();
  if (!(await page.getByTestId("phone-device").innerText()).includes("Ali's Honor")) fail("device row");
  await shot("paired");
  // U4: the status bar shows the phone and its way
  const bar = page.getByTestId("phone-bar");
  await bar.waitFor({ timeout: 7000 });
  if ((await bar.innerText()).trim() !== "📱 Ali's Honor · 🏠 Wi-Fi") fail(`${width}/${scheme} bar: ` + await bar.innerText());
  await page.getByTestId("status-bar").screenshot({ path: `${out}/phone_bar_home_${scheme}_${width}.png` });
  await wide("bar");
  await page.getByTestId("phone-remove").click();
  if (!(await page.getByTestId("phone-remove-ask").innerText()).includes("Remove Ali's Honor?")) fail("remove asks first");
  await shot("remove");
  await page.getByTestId("phone-remove-yes").click();
  await page.getByTestId("phone-none").waitFor();
  await wide("end");
  await page.close();
}
// U4 away: the same bar for the two other ways (previews pick them with ?route=)
for (const [route, words] of [["direct", "🌍 Away · direct"], ["tunnel", "🌍 Away · tunnel"]]) for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); } catch {} });
  await page.goto(base + "?route=" + route);
  await page.getByTestId("feat-settings").click();
  await page.getByTestId("phone-turn-on").click();
  await page.getByTestId("phone-pair").click();
  await page.getByTestId("phone-asking").waitFor({ timeout: 5000 });
  await page.getByTestId("phone-allow").click();
  await page.setViewportSize({ width, height: 900 });
  const bar = page.getByTestId("phone-bar");
  await bar.waitFor({ timeout: 7000 });
  if ((await bar.innerText()).trim() !== `📱 Ali's Honor · ${words}`) fail(`${route} ${width}/${scheme} bar: ` + await bar.innerText());
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${route} ${width}/${scheme}: scrolls sideways`);
  await page.waitForTimeout(150);
  await page.getByTestId("status-bar").screenshot({ path: `${out}/phone_bar_${route}_${scheme}_${width}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "phone link screens: all checks pass");
process.exit(problems ? 1 : 0);
})();
