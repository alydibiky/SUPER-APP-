// LC2 + LC3: Automations → Your tasks. The sample (working days at 09:00, next Sunday 13 Dec; last report with 1 waiting
// for your Yes), Add a task with days I pick, Run now, Off, Delete asks first. Needs you: a task's report. Light/dark,
// 1280 + 390. Usage: npx vite, then SHOT_URL=… SHOT_DIR=… NODE_PATH=$(npm root -g) node scripts/shot_tasks.cjs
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
  await page.getByTestId("feat-autos").click();
  await page.setViewportSize({ width, height: 900 });
  const card = page.getByTestId("agent-tasks");
  await card.waitFor();
  const all = clean(await card.innerText());
  for (const w of ["Your tasks", "Your instruction is the plan", "waits for your Yes on your phone. It never pays.", "New crane tenders",
    "working days (Egypt) at 09:00 · next Sun 13 Dec, 09:00", "Tender 311/2026 Port Said, 100 t crawler, closes 20 Dec", "1 waiting for your Yes",
    "Supplier order status", "Wed, Sun at 17:00", "Run now", "Change", "Delete", "Off"]) {
    if (!all.includes(w)) fail(`${tag}: misses ${w}`);
  }
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await card.screenshot({ path: `${out}/tasks_list_${tag}.png` });
  // Add a task: no name → words; days I pick
  await page.getByTestId("tk-add").click();
  await page.getByTestId("tk-instruction").fill("Read the supplier portal and tell me which orders shipped");
  await page.getByTestId("tk-save").click();
  if (clean(await page.getByTestId("tk-err").innerText()) !== "Give the task a name.") fail(`${tag}: no name`);
  await page.getByTestId("tk-name").fill("Shipped orders");
  await page.getByTestId("tk-time").fill("07:30");
  await page.getByTestId("tk-days").selectOption("pick");
  await page.getByTestId("tk-save").click();
  if (clean(await page.getByTestId("tk-err").innerText()) !== "Pick at least one day.") fail(`${tag}: no days`);
  await page.getByTestId("tk-day-6").check();
  await page.getByTestId("tk-day-2").check();
  await page.getByTestId("tk-form").screenshot({ path: `${out}/tasks_add_${tag}.png` });
  await page.getByTestId("tk-save").click();
  const t3 = clean(await page.getByTestId("tk-t3").innerText());
  if (!t3.includes("Shipped orders") || !t3.includes("Wed, Sun at 07:30")) fail(`${tag}: added ${t3}`);
  // Off / Delete asks first
  await page.getByTestId("tk-t3").getByTestId("tk-onoff").click();
  if (clean(await page.getByTestId("tk-t3").getByTestId("tk-onoff").innerText()) !== "Off") fail(`${tag}: off`);
  await page.getByTestId("tk-t3").getByTestId("tk-delete").click();
  if (!clean(await page.getByTestId("tk-delete-ask").innerText()).includes("Delete the task Shipped orders?")) fail(`${tag}: delete ask`);
  await page.getByTestId("tk-delete-yes").click();
  if (await page.getByTestId("tk-t3").count()) fail(`${tag}: not deleted`);
  await page.close();
}
await browser.close();
if (problems) { console.error(`${problems} problem(s)`); process.exit(1); }
console.log("tasks shots: all checks passed");
})();
