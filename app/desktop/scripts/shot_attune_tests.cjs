// QA2 Attune tests: the list (❌ 10/11, ✅ 5/5), New test → the AI's 11 steps (change any line), Run → ticks live →
// the report (step 5: expected 1,250 · the screen said 1,025); a send step asks first (Allow once / Skip it).
// Light/dark, 1280/390.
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
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 2 : 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-attune").click();
  await page.setViewportSize({ width, height: 900 });
  const list = clean(await page.getByTestId("at-list").innerText());
  for (const w of ["Your tests · 2", "Budget total", "❌ 10/11", "Add a task", "✅ 5/5", "adb ready"]) if (!list.includes(w)) fail(`${tag}: list misses ${w}`);
  await page.getByTestId("at-say").fill("check adding 250 to the budget gives the right total, then add a task “Buy safety shoes”");
  await page.getByTestId("at-write").click();
  await page.getByTestId("at-draft").waitFor();
  const d = clean(await page.getByTestId("at-draft").innerText());
  if (!d.includes("The test the AI wrote · 11 steps — change any line")) fail(`${tag}: draft title`);
  if (!(await page.getByTestId("at-script").inputValue()).includes("check the total says 1,250")) fail(`${tag}: script`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("attune-tests").screenshot({ path: `${out}/attune_new_${tag}.png` });
  // a send step: asks first when it runs
  await page.getByTestId("at-script").fill((await page.getByTestId("at-script").inputValue()) + "\ntap Send report");
  await page.getByTestId("at-script").blur();
  await page.getByTestId("at-asks").waitFor();
  if (!clean(await page.getByTestId("at-asks").innerText()).includes("Steps 12 can send, pay or delete")) fail(`${tag}: asks line`);
  await page.getByTestId("at-name").fill("Budget total + report");
  await page.getByTestId("at-saverun").click();
  await page.getByTestId("at-ask").waitFor({ timeout: 10000 });
  const a = clean(await page.getByTestId("at-ask").innerText());
  if (!a.includes("Step 12: “tap Send report”") || !a.includes("Allow once") || !a.includes("Skip it")) fail(`${tag}: ask ${a}`);
  await page.getByTestId("at-runcard").screenshot({ path: `${out}/attune_ask_${tag}.png` });
  await page.getByTestId("at-skip").click();
  await page.getByTestId("at-result").waitFor({ timeout: 10000 });
  const rc = clean(await page.getByTestId("at-runcard").innerText());
  for (const w of ["FAILED: 10 of 12 passed", "Step 5: expected 1,250 · the screen said “Total: 1,025 EGP”", "skipped by you", "Run again"]) if (!rc.includes(w)) fail(`${tag}: report misses ${w}`);
  await page.getByTestId("at-runcard").screenshot({ path: `${out}/attune_report_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "all checks passed");
process.exit(problems ? 1 : 0);
})();
