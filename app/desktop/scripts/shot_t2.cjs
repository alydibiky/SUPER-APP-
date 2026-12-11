// T2 (Ali's pick 2026-12-06): "the big brain thinks, Jais writes". Ali's Al-Sayer quote: step 1 line, the
// brain's work (code's sums), step 2 line, Jais's Egyptian reply; a reopened chat shows the same. Preview
// stand-ins (switch times are examples until the PX13 measures). English UI, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_t2.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();
const Q = "عايز رد للعميل: عرض السعر 8,551.50 + ضريبة 15%، وعايزين نقدم خصم 10%"; // no currency word: the preview money stand-in would take it
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.goto(base);
  await page.getByTestId("type-box").fill(Q);
  await page.getByTestId("type-box").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 20000 });
  const turn = page.locator(".turn").last();
  const one = clean(await turn.getByTestId("chat-step1").innerText());
  const two = clean(await turn.getByTestId("chat-step2").innerText());
  if (one !== "🔀 Step 1: Qwen3.8 (big brain) works it out") fail(`${tag}: step 1: ${one}`);
  if (two !== "🔀 Step 2: Jais-3 writes it in Egyptian Arabic · switched in 6.1 s") fail(`${tag}: step 2: ${two}`);
  const work = clean(await turn.getByTestId("chat-work").innerText());
  if (!work.includes("Total 9,834.23") || !work.includes("8,850.80") || /RESULT:/.test(work)) fail(`${tag}: work: ${work}`);
  const ans = clean(await turn.getByTestId("md-answer").last().innerText());
  if (!ans.includes("٩٬٨٣٤٫٢٣") || !ans.includes("٨٬٨٥٠٫٨٠")) fail(`${tag}: answer: ${ans}`);
  if (await turn.getByTestId("chat-route").count()) fail(`${tag}: one-model line too`);
  if (/loaded in|switched in/.test(clean(await turn.getByTestId("chat-meta").innerText()))) fail(`${tag}: switch time said twice`);
  if (await turn.getByTestId("chat-writer").count()) fail(`${tag}: a check note when all was fine`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`);
  await turn.screenshot({ path: `${out}/t2_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "T2 shots OK");
process.exit(problems ? 1 : 0);
})();
