// R (Ali's OK R-U1–R-U3, 2026-12-06): the switch line before the answer ("🔀 Arabic question → the Arabic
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
  // 2. Arabic: switch to the Arabic expert → R-U1 line before, R-U2 after, R-U3 button
  await ask(page, "chat-input", Q);
  turn = page.locator(".turn").last();
  const route = clean(await turn.getByTestId("chat-route").innerText());
  if (!/^🔀 Arabic question → the Arabic expert \(.+\) · loaded in 6\.1 s$/.test(route)) fail(`${tag}: route: ${route}`);
  const meta = clean(await turn.getByTestId("chat-meta").innerText());
  if (/loaded in/.test(meta)) fail(`${tag}: load time said twice: ${meta}`);
  if (clean(await turn.getByTestId("chat-brain").innerText()) !== "Answer with the big brain instead") fail(`${tag}: button`);
  await sideways(page, tag);
  await turn.screenshot({ path: `${out}/route_switch_${tag}.png` });
  // 3. the tap: same question, new turn, the big brain, "Your pick", no offer on it
  await turn.getByTestId("chat-brain").click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  turn = page.locator(".turn").last();
  if (clean(await turn.locator(".you").innerText()) !== Q) fail(`${tag}: question not kept word for word`);
  const again = clean(await turn.getByTestId("chat-route").innerText());
  if (!/^🔀 Your pick → .+ · loaded in 9\.4 s$/.test(again)) fail(`${tag}: again: ${again}`);
  if (await turn.getByTestId("chat-brain").count()) fail(`${tag}: brain offered again`);
  await turn.screenshot({ path: `${out}/route_brain_${tag}.png` });
  // 4. the next question is automatic again (this one question only)
  await ask(page, "chat-input", "طب والخصم؟ ازاي أحسبه");
  turn = page.locator(".turn").last();
  const back = clean(await turn.getByTestId("chat-route").innerText());
  if (!back.startsWith("🔀 Arabic question → the Arabic expert")) fail(`${tag}: not back to automatic: ${back}`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "route shots OK");
process.exit(problems ? 1 : 0);
})();
