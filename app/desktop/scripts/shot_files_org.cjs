// Files organizer (OR1–OR4, LC8): Downloads → Suggest groups (4 groups, 11 files; setup.exe stays) → rename a group,
// move a file → before → after (totals add up) → Move them → Put back one → Undo all; Find exact copies (3, 19.4 MB)
// → tick → Delete asks → Recycle Bin → Undo brings them back. Light/dark, 1280/390, no sideways scroll.
// Usage: npx vite, then SHOT_URL=… SHOT_DIR=… NODE_PATH=$(npm root -g) node scripts/shot_files_org.cjs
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
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 2 : 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-files").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("org-suggest").click();
  await page.getByTestId("org-groups").waitFor();
  const g = clean(await page.getByTestId("org-groups").innerText());
  if (!g.startsWith("4 groups for 11 files (1 stay where they are)")) fail(`${tag}: groups ${g.slice(0, 80)}`);
  await page.getByTestId("org-gname").first().fill("Sokhna site (Dec)");
  await page.getByTestId("org-fgroup").first().selectOption("Invoices");
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("org-groups").screenshot({ path: `${out}/files_groups_${tag}.png` });
  await page.getByTestId("org-plan").click();
  const ba = page.getByTestId("org-before-after");
  await ba.waitFor();
  const rows = await ba.locator("tbody tr").allInnerTexts();
  const sum = rows.reduce((s, r) => s + Number(r.split(/\s+/).slice(-2)[0]), 0);
  const total = Number((await page.getByTestId("org-total-mb").innerText()).split(" ")[0]);
  if (Math.abs(sum - total) > 0.05 * rows.length || (await page.getByTestId("org-total-n").innerText()) !== "11") fail(`${tag}: totals ${sum} vs ${total}`);
  if (!clean(await ba.innerText()).includes("📁 Sokhna site (Dec)")) fail(`${tag}: renamed group not used`);
  await ba.screenshot({ path: `${out}/files_plan_${tag}.png` });
  await page.getByTestId("org-move").click();
  await page.getByTestId("org-done").waitFor();
  if (!(await page.getByTestId("org-msg").innerText()).startsWith("Moved 11 files (0 skipped)")) fail(`${tag}: moved`);
  await page.getByTestId("org-undo-one").first().click();
  await page.waitForFunction(() => document.querySelector('[data-testid="org-done"]')?.textContent?.includes("↶"));
  await page.getByTestId("org-undo").click();
  if (!(await page.getByTestId("org-msg").innerText()).startsWith("Put back 10 files")) fail(`${tag}: undo all ${await page.getByTestId("org-msg").innerText()}`);
  // exact copies
  await page.getByTestId("org-dups").click();
  const cp = page.getByTestId("org-copies");
  await cp.waitFor();
  if (!clean(await cp.innerText()).startsWith("3 exact copies (19.4 MB)")) fail(`${tag}: copies ${clean(await cp.innerText()).slice(0, 60)}`);
  for (const b of await page.getByTestId("org-pick").all()) await b.check();
  await page.getByTestId("org-delete").click();
  if (!clean(await page.getByTestId("org-sure").innerText()).startsWith("Move 3 exact copies (19.4 MB) to the Recycle Bin?")) fail(`${tag}: asks`);
  await cp.screenshot({ path: `${out}/files_copies_${tag}.png` });
  await page.getByTestId("org-delete-yes").click();
  await page.getByTestId("org-restore").waitFor();
  if (!clean(await cp.innerText()).startsWith("No exact copies here.")) fail(`${tag}: after delete`);
  await page.getByTestId("org-restore").click();
  await page.waitForFunction(() => document.querySelector('[data-testid="org-msg"]')?.textContent?.startsWith("Brought back 3"));
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "files organizer screenshots OK");
process.exit(problems ? 1 : 0);
})();
