// PA3/PA4: a step from the phone waits for Ali's OK: on the phone ("Waiting for your OK" + the exact details + Yes/No)
// and on the laptop (the same card above the chat). PA4: "Your laptop is asleep or off". Light/dark, phone 390 + laptop 1280.
// Usage: npx vite, then SHOT_URL=… SHOT_DIR=… NODE_PATH=$(npm root -g) node scripts/shot_actions.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const scheme of ["light", "dark"]) {
  // phone
  let page = await browser.newPage({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base + "?phone");
  await page.getByTestId("mb-actions").waitFor();
  const a = (await page.getByTestId("mb-action").innerText()).replace(/\s+/g, " ");
  if (!a.includes("Notion · API-post-page") || !a.includes("Ahmadi GC-15 · 12 Dec") || !a.includes("Runs once, exactly as shown")) fail(`${scheme}: phone card ${a}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${scheme}: phone scrolls sideways`);
  await page.getByTestId("mb-actions").screenshot({ path: `${out}/actions_phone_${scheme}_390.png` });
  await page.getByTestId("mb-action-yes").click();
  await page.getByTestId("mb-actions").waitFor({ state: "detached" });
  await page.close();
  // laptop
  page = await browser.newPage({ viewport: { width: 1280, height: 900 }, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_theme", s); localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_pv_actions", "1"); } catch {} }, scheme);
  await page.goto(base);
  await page.getByRole("button", { name: "Chat", exact: true }).first().click(); // the main screen
  await page.getByTestId("pa-waiting").waitFor();
  await page.getByTestId("pa-waiting").screenshot({ path: `${out}/actions_laptop_${scheme}_1280.png` });
  await page.getByTestId("pa-yes").click();
  if (!(await page.getByTestId("pa-msg").innerText()).startsWith("Done:")) fail(`${scheme}: laptop yes`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "waiting actions screenshots OK");
process.exit(problems ? 1 : 0);
})();
