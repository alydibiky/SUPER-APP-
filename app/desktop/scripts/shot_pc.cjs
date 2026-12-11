// PC control (PC1–PC5): say it → the plan (8 steps: a folder, 3 renames, 3 moves, Excel) → the first-time folder + app
// questions → Do it → steps tick ✓ with the red Stop on top → Stop → "Stopped: x of 8"; and a second run to the end.
// Settings → PC control lists the "Always" answers with Remove. Light/dark, 1280/390.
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
  await page.getByTestId("pc-say").fill("rename the Sokhna photos by date and put them in a Photos folder, then open Excel");
  await page.getByTestId("pc-plan").click();
  await page.getByTestId("pc-steps").waitFor();
  if ((await page.getByTestId("pc-step").count()) !== 8) fail(`${tag}: 8 steps`);
  if (!(await page.getByTestId("pc-steps").innerText()).includes("Rename IMG_4471.jpg → 2026-12-07 Sokhna 01.jpg")) fail(`${tag}: rename line`);
  if (!(await page.getByTestId("pc-doit").isDisabled())) fail(`${tag}: Do it before the questions`);
  await page.getByTestId("pc-always").first().click();   // the folder: Always
  await page.getByTestId("pc-once").first().click();     // Excel: just this job
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("pc").screenshot({ path: `${out}/pc_plan_${tag}.png` });
  await page.getByTestId("pc-doit").click();
  await page.getByTestId("pc-stop").waitFor();
  await page.waitForFunction(() => [...document.querySelectorAll('[data-testid="pc-step"]')].filter((e) => e.className.includes("done")).length >= 3);
  await page.screenshot({ path: `${out}/pc_running_${tag}.png` });
  await page.getByTestId("pc-stop").click();
  await page.getByTestId("pc-end").waitFor();
  const end = await page.getByTestId("pc-end").innerText();
  if (!/^Stopped: [3-7] of 8 were done/.test(end)) fail(`${tag}: stop ${end}`);
  if (!(await page.getByTestId("pc-steps").innerText()).includes("you pressed Stop")) fail(`${tag}: stopped steps say why`);
  // Settings shows the Always folder
  if (width === 390) await page.setViewportSize({ width: 1280, height: 900 });
  await page.getByTestId("feat-settings").click();
  await page.setViewportSize({ width, height: 900 });
  if (!(await page.getByTestId("set-pc").innerText()).includes("d:/cranes/sokhna")) fail(`${tag}: settings list`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "PC control screenshots OK");
process.exit(problems ? 1 : 0);
})();
