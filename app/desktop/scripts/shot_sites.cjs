// LC1: Settings → Sites. The two sample sites from Ali's combined page (Tenders site signed in by you · 30 Nov; supplier
// portal password saved · you asked, 9 Dec), Add a site (http refused in words), Save my password (asked once, the box
// emptied), Forget the password, Remove asks first. Needs you: the website message. Light/dark, 1280 + 390.
// Usage: npx vite, then SHOT_URL=… SHOT_DIR=… NODE_PATH=$(npm root -g) node scripts/shot_sites.cjs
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
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  // Needs you: the website message, and where it was seen
  await page.getByTestId("feat-needs").click();
  await page.setViewportSize({ width, height: 900 });
  const web = page.getByTestId("du-d5");
  await web.waitFor();
  const wt = clean(await web.innerText());
  for (const w of ["Spare-parts supplier portal changed", "Spare-parts order #5531 shipped; arrives Sunday 13 Dec.", "Websites"]) if (!wt.includes(w)) fail(`${tag}: needs-you misses ${w}`);
  await web.getByTestId("du-open").click();
  if (clean(await web.getByTestId("du-seen").innerText()) !== "https://parts.example.com/orders") fail(`${tag}: web open`);
  await web.screenshot({ path: `${out}/sites_needs_${tag}.png` });
  // Settings → Sites
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.locator(".rail .railbtn").first().click();
  await page.getByTestId("feat-settings").click();
  await page.setViewportSize({ width, height: 900 });
  const set = page.getByTestId("set-sites");
  await set.scrollIntoViewIfNeeded();
  const st = clean(await set.innerText());
  for (const w of ["Sites the agent may use", "Tenders site", "signed in by you · 30 Nov", "Spare-parts supplier portal", "password saved · you asked, 9 Dec",
    "Checked every day at 09:00 (Egypt time)", "Last check: changed", "Not checked by the assistant", "Open", "Type my password", "Forget the password", "Save my password",
    "Add a site", "Passwords are kept by Windows, encrypted. The app's code types them in on that site only; the AI never sees them."]) {
    if (!st.includes(w)) fail(`${tag}: sites misses ${w}`);
  }
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await set.screenshot({ path: `${out}/sites_settings_${tag}.png` });
  // Save my password: asked once; Save stays off until a password is written; the box is emptied after
  await page.getByTestId("site-s1").getByTestId("site-save").click();
  const ask = page.getByTestId("site-pw");
  const at = clean(await ask.innerText());
  if (!at.includes("Save the password for Tenders site?") || !at.includes("Kept by Windows, encrypted. Used on that site only. The AI never sees it.")) fail(`${tag}: ask ${at}`);
  if (!(await page.getByTestId("site-pw-save").isDisabled())) fail(`${tag}: save without a password`);
  if (await page.getByTestId("site-pw-pass").getAttribute("type") !== "password") fail(`${tag}: password shown`);
  await page.getByTestId("site-pw-user").fill("ali@example.com");
  await page.getByTestId("site-pw-pass").fill("secret-1");
  await ask.screenshot({ path: `${out}/sites_save_${tag}.png` });
  await page.getByTestId("site-pw-save").click();
  if (await page.getByTestId("site-pw").count()) fail(`${tag}: ask still open`);
  if (!clean(await page.getByTestId("site-s1").getByTestId("site-line").innerText()).startsWith("password saved · you asked")) fail(`${tag}: not saved`);
  if ((await page.content()).includes("secret-1")) fail(`${tag}: the password is still in the page`);
  // Forget it again
  await page.getByTestId("site-s1").getByTestId("site-forget").click();
  if (clean(await page.getByTestId("site-s1").getByTestId("site-line").innerText()) !== "signed in by you · 30 Nov") fail(`${tag}: forget`);
  // Add a site: http refused in words; https added with its time
  await page.getByTestId("site-add").click();
  await page.getByTestId("site-url").fill("http://tenders.example.com");
  await page.getByTestId("site-add-ok").click();
  if (clean(await page.getByTestId("sites-err").innerText()) !== "That address isn't encrypted (http). Use the https address.") fail(`${tag}: http`);
  await page.getByTestId("site-url").fill("orders.example.com/track");
  await page.getByTestId("site-name").fill("Orders");
  await page.getByTestId("site-addtime").fill("10:30");
  await page.getByTestId("site-add-form").screenshot({ path: `${out}/sites_add_${tag}.png` });
  await page.getByTestId("site-add-ok").click();
  const s3 = clean(await page.getByTestId("site-s3").innerText());
  if (!s3.includes("Orders") || !s3.includes("not signed in yet") || !s3.includes("Checked every day at 10:30")) fail(`${tag}: added ${s3}`);
  // Remove asks first
  await page.getByTestId("site-s3").getByTestId("site-remove").click();
  if (!clean(await page.getByTestId("site-remove-ask").innerText()).includes("Remove Orders? Its saved password is forgotten too.")) fail(`${tag}: remove ask`);
  await page.getByTestId("site-remove-yes").click();
  if (await page.getByTestId("site-s3").count()) fail(`${tag}: not removed`);
  await page.close();
}
await browser.close();
if (problems) { console.error(`${problems} problem(s)`); process.exit(1); }
console.log("sites shots: all checks passed");
})();
