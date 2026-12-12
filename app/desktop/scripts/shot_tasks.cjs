// TLD (Ali's OK 2026-12-12): Automations → Tasks, like Claude Duet. Lists Waiting on you 1 · Active 1 · Upcoming 2 ·
// Resolved 2 · All 6; tap a task → its thread with the decision card (Allow once · Edit first · Not now), Mark complete;
// All → Scheduled with switches, Archived, Pause all scheduled tasks; New task form. Light/dark, 1280 + 390.
// Usage: npx vite, then SHOT_URL=… SHOT_DIR=… NODE_PATH=$(npm root -g) node scripts/shot_tasks.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁦-⁩]/g, "").replace(/\s+/g, " ").trim();
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-autos").click();
  await page.setViewportSize({ width, height: 900 });
  const card = page.getByTestId("tasks-board");
  await card.waitFor();
  const all = clean(await card.innerText());
  for (const w of ["Tasks", "New task", "Waiting on you · 1", "Active · 1", "Upcoming · 2", "Resolved · 2", "All · 6",
    "New crane tenders", "Gmail · send the interest email for 311/2026", "Review", "Supplier order status", "working on it now…",
    "Weekly invoice check", "Sun 13 Dec, 08:30", "Sun 13 Dec, 09:00", "It never pays. Only you mark a task complete."]) {
    if (!all.includes(w)) fail(`${tag}: lists miss ${w}`);
  }
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await card.screenshot({ path: `${out}/tasks_list_${tag}.png` });
  // the thread: instruction, reports oldest first, the decision card
  await page.getByTestId("tb-head-waiting").locator("xpath=following-sibling::*[1]").click();
  const th = page.getByTestId("tb-thread");
  await th.waitFor();
  const tt = clean(await th.innerText());
  for (const w of ["‹ Tasks", "working days (Egypt) at 09:00 · next Sun 13 Dec, 09:00", "Check the tenders site", "No new tenders.", "Needs your decision · Gmail · send the interest email for 311/2026",
    "To: tenders@portsaid.example", "Allow once", "Edit first", "Not now", "Mark complete", "Reply to Claude about this task", "Run now", "Turn off", "Archive", "Delete"]) {
    if (!tt.includes(w) && !(w.startsWith("Reply") && (await page.getByTestId("tb-reply-box").getAttribute("placeholder"))?.startsWith(w))) fail(`${tag}: thread misses ${w}`);
  }
  if (tt.indexOf("No new tenders.") > tt.indexOf("2 new tenders")) fail(`${tag}: reports not oldest first`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: thread scrolls sideways`);
  await th.screenshot({ path: `${out}/tasks_thread_${tag}.png` });
  await page.getByTestId("tb-allow").click();
  await page.getByTestId("tb-said").waitFor();
  if (!clean(await page.getByTestId("tb-said").innerText()).includes("Sent (preview).")) fail(`${tag}: allow`);
  if (await page.getByTestId("tb-card").count()) fail(`${tag}: card still there`);
  await page.getByTestId("tb-complete").click();
  await page.getByTestId("tb-back").click();
  const after = clean(await card.innerText());
  if (!after.includes("Waiting on you · 0") || !after.includes("Resolved · 3") || !after.includes("Nothing is waiting on you.")) fail(`${tag}: after complete ${after.slice(0, 200)}`);
  // All: scheduled with switches, archive, pause all
  await page.getByTestId("tb-chip-all").click();
  const a = page.getByTestId("tb-all");
  const at = clean(await a.innerText());
  for (const w of ["▾ Scheduled · 3", "working days (Egypt) at 09:00", "● On", "▸ Resolved · 3", "▸ Archived · 0", "Pause all scheduled tasks"]) if (!at.includes(w)) fail(`${tag}: all misses ${w}`);
  await page.getByTestId("tb-sched-t2").getByTestId("tb-switch").click();
  if (clean(await page.getByTestId("tb-sched-t2").getByTestId("tb-switch").innerText()) !== "○ Off") fail(`${tag}: switch`);
  await page.getByTestId("tb-pauseall-box").check();
  if (!clean(await page.getByTestId("tb-paused").innerText()).includes("All scheduled tasks are paused")) fail(`${tag}: paused banner`);
  await card.screenshot({ path: `${out}/tasks_all_${tag}.png` });
  await page.getByTestId("tb-resume").click();
  await page.getByTestId("tb-sched-t2").getByTestId("tb-switch").click();
  // New task: no name → words; days I pick
  await page.getByTestId("tk-add").click();
  await page.getByTestId("tk-instruction").fill("Read the supplier portal and tell me which orders shipped");
  await page.getByTestId("tk-save").click();
  if (clean(await page.getByTestId("tk-err").innerText()) !== "Give the task a name.") fail(`${tag}: no name`);
  await page.getByTestId("tk-name").fill("Shipped orders");
  await page.getByTestId("tk-time").fill("07:30");
  await page.getByTestId("tk-days").selectOption("pick");
  await page.getByTestId("tk-day-6").check();
  await page.getByTestId("tk-day-2").check();
  await page.getByTestId("tk-form").screenshot({ path: `${out}/tasks_add_${tag}.png` });
  await page.getByTestId("tk-save").click();
  if (!clean(await page.getByTestId("tb-all").innerText()).includes("Shipped orders")) fail(`${tag}: not added`);
  await page.close();
}
await browser.close();
if (problems) { console.error(`${problems} problem(s)`); process.exit(1); }
console.log("tasks shots: all checks passed");
})();
