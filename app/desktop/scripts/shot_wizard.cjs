// W (Ali's OK W-U1–W-U5, 2026-12-06): the first-run wizard — Welcome (language, your name), Laptop check
// with GPU memory too low (4 GB) and the MyASUS guide one step at a time, after "Check again" with 64 GB,
// Your AI models before any tap (nothing downloads), while downloading (Arabic first), and Settings →
// "Open the setup wizard again". Preview stand-in = the mock-up's laptop with the real model list's sizes.
// English, light + dark, 1280 + 390. Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_wizard.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`); };
async function open(width, scheme, init) {
  const page = await browser.newPage({ viewport: { width, height: width === 390 ? 844 : 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((i) => { try { localStorage.setItem("sa_lang", "en"); } catch {} window.__previewWizard = true; window.__previewWizardInit = i; }, init);
  await page.goto(base);
  await page.getByTestId("wizard").waitFor();
  return page;
}
const shot = (page, name, tag) => page.screenshot({ path: `${out}/wizard_${name}_${tag}.png`, fullPage: false });
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  let page = await open(width, scheme, { gpu_mb: 4096 });
  // 1. Welcome
  if (!clean(await page.getByTestId("wizard").innerText()).includes("Super App runs on this laptop. Your files, chats and memory stay here.")) fail(`${tag}: welcome`);
  await page.getByTestId("wiz-name").fill("Ali");
  await sideways(page, tag);
  await shot(page, "1welcome", tag);
  await page.getByTestId("wiz-next").click();
  // 2. Laptop check: 128 GB ✓, Radeon ✓, 4 GB ⚠ (needs 64), 612 GB ✓, the guide
  const row = async (k) => clean(await page.getByTestId("wiz-row-" + k).innerText());
  if (!(await row("ram")).startsWith("Memory (RAM) 128 GB ✓")) fail(`${tag}: ram ${await row("ram")}`);
  if (!(await row("gpu")).startsWith("Graphics AMD Radeon 8060S Graphics ✓")) fail(`${tag}: gpu ${await row("gpu")}`);
  if (await row("gpu_mem") !== "GPU memory 4 GB ⚠ Needs 64 GB") fail(`${tag}: gpu mem ${await row("gpu_mem")}`);
  if (!(await row("disk")).startsWith("Free disk 612 GB ✓")) fail(`${tag}: disk ${await row("disk")}`);
  const guide = clean(await page.getByTestId("wiz-guide").innerText());
  if (!guide.includes("GPU memory is a Windows setting, so the app can't change it. I'll guide you:") || !guide.includes("choose 64 GB")) fail(`${tag}: guide ${guide}`);
  await sideways(page, tag);
  await shot(page, "2check", tag);
  await page.getByTestId("wiz-show").click();
  for (const [i, want] of ["Press the Start button, type MyASUS and open it.", "Open Device Settings, then General, then Power & Performance.", "Find “Memory Allocated to GPU” and choose 64 GB.", "Restart the laptop. Then open Super App and press Check again."].entries()) {
    const s = clean(await page.getByTestId("wiz-onestep").innerText());
    if (s !== want) fail(`${tag}: step ${i + 1}: ${s}`);
    if (i === 0) await shot(page, "2step1", tag);
    if (i < 3) await page.getByTestId("wiz-nextstep").click();
  }
  // Ali changed it in MyASUS and restarted: Check again shows 64 GB (Windows reports 63.9) and the guide goes away
  await page.evaluate(() => window.__previewWizardSet({ gpu_mb: 65_400 }));
  await page.getByTestId("wiz-again").click();
  await page.waitForTimeout(200);
  if (await row("gpu_mem") !== "GPU memory 63.9 GB ✓") fail(`${tag}: after check ${await row("gpu_mem")}`);
  if (await page.getByTestId("wiz-guide").count()) fail(`${tag}: guide still shown`);
  await shot(page, "2fixed", tag);
  await page.getByTestId("wiz-next").click();
  // 3. Your AI models: sizes + licences, nothing downloading until the tap
  const first = clean(await page.getByTestId("wiz-first").innerText());
  if (first !== "Jais-3 first (20.8 GB), so you can chat in about 15 min on a 200 Mbit/s line; the big brain keeps downloading in the background.") fail(`${tag}: first ${first}`);
  if (clean(await page.getByTestId("wiz-total").innerText()) !== "Total 99.6 GB") fail(`${tag}: total`);
  const ms = clean(await page.getByTestId("wiz-models").innerText());
  if (!ms.includes("Licence: Apache-2.0") && !ms.includes("Apache-2.0")) fail(`${tag}: licence ${ms}`);
  if (!ms.includes("Qwen Community 1.0")) fail(`${tag}: brain licence`);
  if (await page.getByTestId("wiz-pause").count()) fail(`${tag}: downloading before the tap`);
  // WZ3 + IN3 (Ali 2026-12-10): what is left, and which drive (99.6 GB + 10 % room = 109.5 GB)
  if ((await page.getByTestId("wiz-left").innerText()) !== "Last step") fail(`${tag}: left line`);
  const place = clean(await page.getByTestId("wiz-place").innerText());
  if (!place.startsWith("💾 The models go on C:\\ (612 GB free, 109.5 GB needed with room)")) fail(`${tag}: place ${place}`);
  await sideways(page, tag);
  await shot(page, "3models", tag);
  await page.getByTestId("wiz-place-change").click();
  const dr = clean(await page.getByTestId("wiz-drives").innerText());
  for (const w of ["C:\\ · 612 GB free · now", "D:\\ · 900 GB free", "E:\\ · 40 GB free: not enough", "Keep C:\\"]) if (!dr.includes(w)) fail(`${tag}: drives miss ${w}: ${dr}`);
  if (await page.getByTestId("wiz-drive-E").count() || await page.getByTestId("wiz-drive-C").count()) fail(`${tag}: a drive without room (or the current one) offered`);
  if (!(await page.getByTestId("wiz-drive-D").count())) fail(`${tag}: D: not offered`);
  await sideways(page, tag);
  await shot(page, "3drives", tag);
  await page.getByText("Keep C:\\").click();
  await page.getByTestId("wiz-download").click();
  await page.waitForTimeout(2300);
  if (await page.getByTestId("wiz-place-change").count()) fail(`${tag}: drive change offered while models download`);
  if (!clean(await page.getByTestId("wiz-place").innerText()).includes("Models are already on this drive, so they stay here.")) fail(`${tag}: has-models line`);
  await page.getByTestId("wiz-pause").click();
  await page.waitForTimeout(300);
  await page.getByTestId("wiz-download").click();
  await page.waitForTimeout(4300);
  if (!(await page.getByTestId("wiz-pause").count())) fail(`${tag}: no Pause while downloading`);
  const f2 = clean(await page.getByTestId("wiz-first").innerText());
  if (!/^Jais-3 first \(20\.8 GB\): you can chat in about \d+ min \d+ s; the big brain keeps downloading in the background\.$/.test(f2)) fail(`${tag}: downloading line ${f2}`);
  const jais = clean(await page.getByTestId("wiz-model-jais").innerText());
  if (!/\d+ ?%/.test(jais)) fail(`${tag}: jais progress ${jais}`);
  if (/\d+ ?%/.test(clean(await page.getByTestId("wiz-model-brain").innerText()))) fail(`${tag}: brain started before Jais finished`);
  await shot(page, "3downloading", tag);
  await page.close();
  // Settings → open the wizard again (W-U5)
  const p2 = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  p2.on("pageerror", (e) => fail("page error: " + e.message));
  await p2.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await p2.goto(base);
  if (await p2.getByTestId("wizard").count()) fail(`${tag}: wizard shown in a normal preview`);
  await p2.getByRole("button", { name: "All", exact: true }).click().catch(() => {});
  await p2.getByTestId("feat-settings").click();
  await p2.setViewportSize({ width, height: 900 });
  await p2.getByTestId("set-wizard").waitFor();
  await p2.getByTestId("settings").screenshot({ path: `${out}/wizard_settings_${tag}.png`, clip: undefined }).catch(() => {});
  await p2.getByTestId("set-wizard").click();
  await p2.getByTestId("wizard").waitFor();
  await p2.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "wizard shots OK");
process.exit(problems ? 1 : 0);
})();
