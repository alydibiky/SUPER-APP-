// Handwriting → typed text (PDF app U7): write a margin note with Draw (3 strokes) → after a short pause the AI's
// reading shows as a "Handwritten" card beside its sentence (preview plays a labelled example reading) → "See my
// handwriting" shows the ink. English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_ink.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ${e.message}`));
  page.on("console", (m) => { if (m.type() === "error") fail(`${tag}: console: ${m.text()}`); });
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByRole("button", { name: "All", exact: true }).click().catch(() => {});
  await page.getByTestId("feat-pdf").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("pdf-open").click();
  await page.getByTestId("pdf-restored").waitFor();
  const notes = page.getByTestId("pdf-note");
  const before = await notes.count();
  await page.getByTestId("pdf-tool-draw").click();
  const pb = await page.locator(".pdfpage").first().boundingBox();
  const k = pb.width / 595;
  // three short strokes, one after another, in the right margin by the 4th line
  for (let s = 0; s < 3; s++) {
    const now = await page.locator(".pdfpage").first().boundingBox();
    if (Math.abs(now.y - pb.y) > 0.5) fail(`${tag}: the page moved under the pen before stroke ${s + 1} (${pb.y} → ${now.y})`);
    const x = pb.x + (512 + s * 22) * k, y = pb.y + 171 * k;
    await page.mouse.move(x, y); await page.mouse.down();
    for (let i = 1; i <= 6; i++) await page.mouse.move(x + i * 3 * k, y + (i % 2 ? -5 : 4) * k);
    await page.mouse.up();
  }
  if ((await page.locator(".pdfpage .mk polyline").count()) < 3) fail(`${tag}: ink not drawn`);
  await page.waitForFunction((n) => document.querySelectorAll("[data-testid=pdf-note]").length > n, before, { timeout: 8000 }).catch(() => fail(`${tag}: no Handwritten card`));
  const card = notes.filter({ hasText: "Handwritten" }).last();
  const txt = clean(await card.innerText());
  if (!txt.includes("Check the wind on site before the 7 am lift")) fail(`${tag}: reading: ${txt}`);
  if (!txt.includes("Read from your handwriting by the AI: check it")) fail(`${tag}: check line: ${txt}`);
  await card.getByTestId("pdf-see-ink").click();
  if (!(await card.locator("img.inkpic").evaluate((i) => i.complete && i.naturalWidth > 20))) fail(`${tag}: ink picture`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await card.scrollIntoViewIfNeeded();
  await page.getByTestId("pdf").screenshot({ path: `${out}/pdf_ink_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "ink: all checks pass");
process.exit(problems ? 1 : 0);
})();
