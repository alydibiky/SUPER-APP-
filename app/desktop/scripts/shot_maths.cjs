// The maths card and panel (X-U1–U4, Ali's OK 2026-12-05): "solve x² − 25x + 150 = 0" → I understood + Edit,
// x = 10 , x = 15, "Exact · ✓ checked", Show steps (5) each ✓; Edit → maths panel → 150 → 144 → Solve → 9 and 16;
// "Ask the AI about this" fills the chat box; x⁵ − x + 1 = 0 → approximate in coral with the counts.
// Real helper results (mathsPreview.ts). English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_maths.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}${width === 390 ? "_390" : ""}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.goto(base);
  await page.getByTestId("type-box").fill("solve x² − 25x + 150 = 0");
  await page.getByTestId("type-box").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  await page.setViewportSize({ width, height: 900 });
  const card = page.getByTestId("maths-card").last();
  const und = await card.getByTestId("maths-understood").innerText();
  if (!und.includes("x² − 25x + 150 = 0")) fail(`${tag}: understood: ${und}`);
  if ((await card.getByTestId("maths-answer").innerText()).replace(/[⁨⁩]/g, "") !== "x = 10 , x = 15") fail(`${tag}: answer`);
  if (!(await card.getByTestId("maths-kind").innerText()).includes("✓ checked (put back → 0)")) fail(`${tag}: kind`);
  await card.getByTestId("maths-steps-btn").click();
  const steps = card.getByTestId("maths-steps").locator("li");
  if ((await steps.count()) !== 5) fail(`${tag}: steps ${await steps.count()}`);
  if ((await card.locator(".okmark").count()) !== 5) fail(`${tag}: not every step has ✓`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/maths_steps_${tag}.png` });
  // Edit → the panel, filled from the chat
  await card.getByTestId("maths-edit").click();
  const expr = page.getByTestId("maths-expr");
  if ((await expr.inputValue()) !== "x^2 - 25x + 150 = 0") fail(`${tag}: panel not filled: ${await expr.inputValue()}`);
  await expr.fill("x^2 - 25x + 144 = 0");
  await page.getByTestId("maths-solve").click();
  const pans = page.getByTestId("maths-panel").getByTestId("maths-answer");
  await pans.waitFor({ timeout: 5000 });
  if ((await pans.innerText()).replace(/[⁨⁩]/g, "") !== "x = 9 , x = 16") fail(`${tag}: panel answer`);
  await page.getByTestId("maths-panel").getByTestId("maths-steps-btn").click();
  await page.screenshot({ path: width === 390 ? `${out}/maths_phone_${scheme}.png` : `${out}/maths_panel_${tag}.png` });
  await page.getByTestId("maths-tochat").click();
  if ((await page.getByTestId("chat-input").inputValue()) !== "Solve: x^2 - 25x + 144 = 0") fail(`${tag}: chat box: ${await page.getByTestId("chat-input").inputValue()}`);
  if (await page.getByTestId("maths-panel").count()) fail(`${tag}: panel still open`);
  // X-U4
  await page.getByTestId("chat-input").fill("solve x^5 - x + 1 = 0");
  await page.getByTestId("chat-input").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const k = page.getByTestId("maths-card").last().getByTestId("maths-kind");
  if ((await k.innerText()) !== "Approximate: this one has no exact formula; 1 real answer, 4 complex") fail(`${tag}: approx: ${await k.innerText()}`);
  if (!(await k.getAttribute("class")).includes("coral")) fail(`${tag}: approx not coral`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/maths_approx_${tag}.png` });
  // the 🧮 button opens an empty panel
  await page.getByTestId("maths-panel-btn").click();
  if ((await page.getByTestId("maths-expr").inputValue()) !== "") fail(`${tag}: empty panel not empty`);
  await page.getByTestId("maths-op-det").click();
  await page.getByTestId("maths-matrix").fill("1 2\n3");
  await page.getByTestId("maths-solve").click();
  if (!(await page.getByTestId("maths-error").innerText()).includes("same number of entries")) fail(`${tag}: uneven matrix not refused`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "Maths screenshots OK");
process.exit(problems ? 1 : 0);
})();
