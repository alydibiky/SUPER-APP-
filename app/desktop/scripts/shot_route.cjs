// R (Ali's OK R-U1–R-U3, 2026-12-06; Arabic part changed by T2 the same day): the switch line before the answer ("🔀 Arabic question → the Arabic
// expert (…) · loaded in 6.1 s"), the model line after it, and "Answer with the big brain instead" (this one
// question only, then back to automatic). Preview stand-ins (load times are examples until the PX13 measures).
// English, light + dark, 1280 + 390. Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_route.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`); };
async function ask(page, box, text) {
  await page.getByTestId(box).fill(text);
  await page.getByTestId(box).press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
}
const Q = "ازاي أحسب ضريبة القيمة المضافة على عرض السعر؟";
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.goto(base);
  // 1. English: the big brain is already in memory → no switch line, no offer
  await ask(page, "type-box", "What is a crane?");
  let turn = page.locator(".turn").last();
  if (await turn.getByTestId("chat-route").count()) fail(`${tag}: switch line with no switch`);
  if (await turn.getByTestId("chat-brain").count()) fail(`${tag}: brain offered to the brain`);
  // 2. Arabic: T2 (Ali's pick 2026-12-06) — two step lines instead of the one-model line, no offer
  await ask(page, "chat-input", Q);
  turn = page.locator(".turn").last();
  if (await turn.getByTestId("chat-route").count()) fail(`${tag}: one-model line on a two-step answer`);
  if (!(await turn.getByTestId("chat-step1").count()) || !(await turn.getByTestId("chat-step2").count())) fail(`${tag}: step lines missing`);
  if (await turn.getByTestId("chat-brain").count()) fail(`${tag}: brain offered after the brain thought`);
  // 3. English again: Jais is in memory now → the switch line back to the big brain
  await ask(page, "chat-input", "And what is a jib?");
  turn = page.locator(".turn").last();
  const route = clean(await turn.getByTestId("chat-route").innerText());
  if (!/^🔀 Everyday question → the big brain \(.+\) · loaded in 9\.4 s$/.test(route)) fail(`${tag}: route: ${route}`);
  const meta = clean(await turn.getByTestId("chat-meta").innerText());
  if (/loaded in/.test(meta)) fail(`${tag}: load time said twice: ${meta}`);
  await sideways(page, tag);
  await turn.screenshot({ path: `${out}/route_switch_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "route shots OK");
process.exit(problems ? 1 : 0);
})();
