// S (Ali's OK S-U1–S-U5, 2026-12-06): the Strength tests screen — the example table (exactly the mock-up),
// coral below 70 %, Run again asks first, the run with Stop, a real-looking run (preview stand-in) with
// "Without tools" and Compare models, and the reminder after a model change. English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_strength.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`); };
async function open(width, scheme, seed) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 1000 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.goto(base);
  if (seed) await page.evaluate((st) => window.__previewStrengthSeed(st), seed === "stale");
  await page.getByRole("button", { name: "All", exact: true }).click().catch(() => {});
  await page.getByTestId("feat-strength").click();
  await page.setViewportSize({ width, height: 1000 });
  await page.getByTestId("strength").waitFor();
  return page;
}
const cell = async (page, a, l) => clean(await page.getByTestId(`str-${a}-${l}`).innerText());
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  // 1. no run yet: the mock-up's example, marked
  let page = await open(width, scheme, null);
  if (clean(await page.getByTestId("str-sub").innerText()) !== "Share right per level · with tools · example numbers until run on the PX13") fail(`${tag}: sub`);
  if (await cell(page, "maths", 5) !== "41 %" || await cell(page, "coding", 4) !== "61 %" || await cell(page, "arabic", 4) !== "70 %") fail(`${tag}: example cells`);
  if (!(await page.getByTestId("str-maths-5").getAttribute("class")).includes("weak")) fail(`${tag}: 41 % not coral`);
  if ((await page.getByTestId("str-arabic-4").getAttribute("class")).includes("weak")) fail(`${tag}: 70 % coral`);
  const weak = clean(await page.getByTestId("str-weak").innerText());
  if (weak !== "Below 70 % (coral): the app suggests Ask Claude for these questions (Maths 5, Egyptian Arabic 5, Documents 5, Coding 4–5, Crane work 5).") fail(`${tag}: weak: ${weak}`);
  if (clean(await page.getByTestId("str-run").innerText()) !== "Run the tests (≈ 40 min)") fail(`${tag}: run button`);
  if (clean(await page.getByTestId("str-without").innerText()) !== "Without tools: 58 % maths") fail(`${tag}: without link`);
  await sideways(page, tag);
  await page.getByTestId("strength").screenshot({ path: `${out}/strength_example_${tag}.png` });
  // 2. Run asks first; then the run with Stop
  await page.getByTestId("str-run").click();
  const ask = clean(await page.getByTestId("str-ask").innerText());
  if (!ask.startsWith("Run the strength tests now? About 40 min on this laptop.")) fail(`${tag}: ask: ${ask}`);
  await page.getByTestId("strength").screenshot({ path: `${out}/strength_ask_${tag}.png` });
  await page.getByTestId("str-yes").click();
  await page.getByTestId("str-running").waitFor();
  await page.waitForTimeout(2300);
  const run = clean(await page.getByTestId("str-running").innerText());
  if (!/^Running… \d+ of 200 answers Stop$/.test(run)) fail(`${tag}: running: ${run}`);
  await page.getByTestId("strength").screenshot({ path: `${out}/strength_running_${tag}.png` });
  await page.getByTestId("str-stop").click();
  await page.getByTestId("str-run").waitFor();
  await page.close();
  // 3. after a run (preview stand-in) + a model change: reminder, without tools, compare
  page = await open(width, scheme, "stale");
  if (!clean(await page.getByTestId("str-sub").innerText()).startsWith("Share right per level · with tools · run on 6 Dec 2026")) fail(`${tag}: run sub`);
  if (!(await page.getByTestId("str-stale").count())) fail(`${tag}: no reminder`);
  if (clean(await page.getByTestId("str-run").innerText()) !== "Run again (≈ 40 min)") fail(`${tag}: run again`);
  if (!(await page.getByTestId("str-cmp").count())) fail(`${tag}: no compare table`);
  await page.getByTestId("strength").screenshot({ path: `${out}/strength_run_${tag}.png` });
  await page.getByTestId("str-without").click();
  if (await cell(page, "maths", 3) !== "58 %") fail(`${tag}: without tools maths 3`);
  if (clean(await page.getByTestId("str-without").innerText()) !== "Back to with tools") fail(`${tag}: back link`);
  await page.getByTestId("strength").screenshot({ path: `${out}/strength_without_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "strength shots OK");
process.exit(problems ? 1 : 0);
})();
