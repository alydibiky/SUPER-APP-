// Settings → Connections (Ali's OK U1–U9), light and dark, 1280 and 390. Checks: 5 apps; Excel and Gmail reading
// only (example data); Allow sending → "sending allowed · always asks" and the table says "asks every time", never
// "on"; Disconnect asks first; Connect on an app whose sign-in isn't built says so. Run with `npx vite` on 1420.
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
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-settings").click();
  const sec = page.getByTestId("set-conn");
  await sec.waitFor();
  await page.setViewportSize({ width, height: 900 });
  await page.waitForTimeout(600);
  await sec.scrollIntoViewIfNeeded();
  if ((await page.locator(".cn-card").count()) !== 5) fail(`${tag}: not 5 apps`);
  // X5: Excel and files on OneDrive = the OneDrive folder on the laptop (example data outside the app)
  const xl = clean(await page.getByTestId("cn-card-onedrive").innerText());
  if (!xl.includes("reading the folder") || !xl.includes("C:\\Users\\Ali\\OneDrive") || !xl.includes("3 Excel and CSV files") || !xl.includes("Price list 2026.xlsx")) fail(`${tag}: excel card ${xl}`);
  if (await page.getByTestId("cn-disc-onedrive").count()) fail(`${tag}: the folder card has no Disconnect`);
  const gm = clean(await page.getByTestId("cn-card-gmail").innerText());
  if (!gm.includes("reading only") || !gm.includes("Today: read 14 · sent: nothing")) fail(`${tag}: gmail ${gm}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await sec.screenshot({ path: `${out}/connections_cards_${tag}.png` });
  await page.getByTestId("cn-send-gmail").click();
  // GG-U5: Gmail asks Google once more (for send permission) before the switch turns on, so wait for it
  await page.getByTestId("cn-card-gmail").getByText("sending allowed · always asks").waitFor({ timeout: 5000 }).catch(() => {});
  if (!clean(await page.getByTestId("cn-card-gmail").innerText()).includes("sending allowed · always asks")) fail(`${tag}: allow sending`);
  await page.getByTestId("cn-connect-outlook").click();
  if (!clean(await page.getByTestId("cn-note-outlook").innerText()).startsWith("This sign-in isn't built yet")) fail(`${tag}: connect note`);
  await page.getByTestId("cn-xl-choose").click();
  if (!(await page.getByTestId("cn-xl-reset").count())) fail(`${tag}: no way back to OneDrive's folder`);
  await page.getByTestId("cn-table").click();
  const tb = clean(await page.getByTestId("cn-tbl").innerText());
  // the phone shows App · Read · Send (as on the agreed page); wider screens add Drafts, Save files, Permissions
  const want = width === 390 ? "Gmail ✓ on asks every time O Outlook" : "Gmail ✓ on ✓ on asks every time — gmail.readonly · gmail.send";
  if (!tb.includes(want)) fail(`${tag}: table ${tb}`);
  if (/Send[^]*\bon\b by itself/.test(tb)) fail(`${tag}: sends by itself`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: table scrolls the page sideways`);
  if (!tb.includes(width === 390 ? "Excel and files on OneDrive ✓ on —" : "Excel and files on OneDrive ✓ on — — —")) fail(`${tag}: excel row ${tb}`);
  await sec.screenshot({ path: `${out}/connections_table_${tag}.png` });
  await page.getByTestId("cn-cards").click();
  await page.getByTestId("cn-disc-gmail").click();
  await page.getByTestId("cn-yes-gmail").waitFor();
  if (width === 1280) await sec.screenshot({ path: `${out}/connections_ask_${scheme}.png` });
  await page.getByTestId("cn-yes-gmail").click();
  if (!clean(await page.getByTestId("cn-card-gmail").innerText()).includes("not connected")) fail(`${tag}: disconnect`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problems` : "connections: all checks pass");
process.exit(problems ? 1 : 0);
})();
