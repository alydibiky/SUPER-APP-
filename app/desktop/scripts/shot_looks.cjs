// Three looks (DS3/DS3b, Ali's OK 2026-12-06): "Make a PowerPoint about our crane fleet for Al-Sayer Group" →
// the first slide in 3 looks (real pictures from the real design engine, scripts/looks_fixture.py) → "3 more"
// → Mix: Nile gold colours + Site steel style → the mix shown first → Use this → the deck's card with its
// real slides. English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_looks.cjs
const { chromium } = require("playwright");
const { execFileSync } = require("child_process");
const fs = require("fs");
const os = require("os");
const path = require("path");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const fx = path.join(fs.mkdtempSync(path.join(os.tmpdir(), "looks-")), "looks.json");
execFileSync("python3", ["-I", path.join(__dirname, "looks_fixture.py"), fx], { stdio: "inherit" });
const data = JSON.parse(fs.readFileSync(fx, "utf8"));
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "");
const titles = async (card) => { const t = []; for (let i = 0; i < 3; i++) t.push(clean(await card.getByTestId("look-title-" + i).innerText())); return t; };
const pics = (card) => card.locator("img").evaluateAll((xs) => xs.map((x) => x.complete && x.naturalWidth > 0));
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}${width === 390 ? "_390" : ""}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((d) => { try { localStorage.setItem("sa_lang", "en"); } catch {} globalThis.__SA_LOOKS = d; }, data);
  await page.goto(base);
  await page.getByTestId("type-box").fill("Make a PowerPoint about our crane fleet for Al-Sayer Group");
  await page.getByTestId("type-box").press("Enter");
  await page.setViewportSize({ width, height: 900 });
  // round 1: the assistant's look first ("Fleet decks" fits the message; its look is Site steel)
  let card = page.getByTestId("looks-card");
  await card.waitFor();
  await page.waitForTimeout(300);
  let t = await titles(card);
  if (!clean(await page.getByTestId("using").last().innerText()).startsWith("Using: Fleet decks")) fail(`${tag}: using chip`);
  if (t.join("|") !== "1 · Site steel|2 · Nile gold|3 · Blueprint") fail(`${tag}: round 1: ${t}`);
  if ((await pics(card)).filter(Boolean).length !== 3) fail(`${tag}: round 1 pictures didn't load`);
  if (!clean(await card.innerText()).includes("Here are 3 looks for the first slide.")) fail(`${tag}: title`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: screen scrolls sideways`);
  await card.screenshot({ path: `${out}/looks_${tag}.png` });
  // 3 more: three new looks
  await card.getByTestId("looks-more").click();
  await page.waitForFunction(() => document.querySelector('[data-testid="look-title-0"]')?.textContent?.includes("Desert"));
  card = page.getByTestId("looks-card");
  t = await titles(card);
  if (t.join("|") !== "1 · Desert|2 · Plain|3 · Nile gold colours, Site steel style") fail(`${tag}: 3 more: ${t}`);
  // Mix: colours of Plain + style of Desert is offered; Ali picks Nile gold colours + Site steel style from a fresh round
  await card.getByTestId("looks-mix").click();
  const cols = await card.getByTestId("looks-mix-colours").locator("option").allInnerTexts();
  const sts = await card.getByTestId("looks-mix-style").locator("option").allInnerTexts();
  if (cols.join("|") !== "Desert|Plain|Nile gold" || sts.join("|") !== "Desert|Plain|Site steel") fail(`${tag}: mix choices ${cols} / ${sts}`);
  await card.getByTestId("looks-mix-colours").selectOption("nile");
  await card.getByTestId("looks-mix-style").selectOption("steel");
  if (width === 1280) await card.screenshot({ path: `${out}/looks_mixrow_${tag}.png` });
  await card.getByTestId("looks-mix-go").click();
  await page.waitForFunction(() => document.querySelector('[data-testid="looks-card"] b')?.textContent?.includes("Your mix is first"));
  card = page.getByTestId("looks-card");
  t = await titles(card);
  if (!t[0].startsWith("1 · Nile gold colours, Site steel style")) fail(`${tag}: mix first: ${t}`);
  await page.waitForTimeout(300);
  await card.screenshot({ path: `${out}/looks_mix_${tag}.png` });
  // Use this → the deck in the mix, with its real slides on the card
  await card.getByTestId("look-use-0").click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const fc = page.getByTestId("file-card").last();
  const dl = clean(await fc.getByTestId("file-design").innerText());
  if (dl !== "✓ Design check 100/100 · Nile gold colours, Site steel style") fail(`${tag}: design line: ${dl}`);
  const slides = await fc.getByTestId("file-pages").locator("img").evaluateAll((xs) => xs.map((x) => [x.alt, x.complete && x.naturalWidth > 0]));
  if (slides.length !== 4 || !slides.every(([a, ok]) => ok && a.startsWith("Slide "))) fail(`${tag}: card slides ${JSON.stringify(slides)}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: screen scrolls sideways (card)`);
  await page.waitForTimeout(200);
  await page.locator(".turn").last().screenshot({ path: `${out}/looks_deck_${tag}.png` });
  await page.close();
}
await browser.close();
if (problems) { console.error(problems + " problems"); process.exit(1); }
console.log("looks screenshots OK");
})();
