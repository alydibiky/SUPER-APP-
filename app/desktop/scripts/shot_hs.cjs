// HS2 + HS5 (Ali's picks): the small tag under handwriting and "Turn into text" on any ink, in the real screen.
// The preview plays the model's other answers through localStorage "sa_ink_preview" (slow | cant_read | no_model |
// not_writing). Checks each state, then shoots it: English, light + dark, 1280 + 390.
//   reading  → "Reading…" under the ink, no card yet
//   cant     → "Couldn't read · Type it · Try again"; Type it → an empty card linked to the ink, the tag goes
//   waiting  → "Waiting for the Photos model · Turn it on"; Turn it on → the Models screen
//   drawing  → no tag, no card; right-click → menu; Turn into text → the Handwritten card; the ink stays
//   colour   → Change colour (the Draw tool's 4 colours) → red: same strokes, same card, no new reading
// Usage: npx vite --port 1437, then SHOT_URL=http://localhost:1437/ NODE_PATH=$(npm root -g) node scripts/shot_hs.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();

async function open(width, scheme, play) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 2 : 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ${e.message}`));
  page.on("console", (m) => { if (m.type() === "error") fail(`${tag}: console: ${m.text()}`); });
  await page.addInitScript(([s, p]) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_theme", s); localStorage.setItem("sa_ink_preview", p); } catch {} }, [scheme, play]);
  await page.goto(base);
  await page.getByRole("button", { name: "All", exact: true }).click().catch(() => {});
  await page.getByTestId("feat-pdf").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("pdf-open").click();
  await page.getByTestId("pdf-restored").waitFor();
  return page;
}
/** Three strokes in the right margin by the 4th line (as shot_ink.cjs), → the ink's middle on screen. */
async function write(page) {
  await page.getByTestId("pdf-tool-draw").click();
  const pb = await page.locator(".pdfpage").first().boundingBox();
  const k = pb.width / 595;
  for (let s = 0; s < 3; s++) {
    const x = pb.x + (512 + s * 22) * k, y = pb.y + 171 * k;
    await page.mouse.move(x, y); await page.mouse.down();
    for (let i = 1; i <= 6; i++) await page.mouse.move(x + i * 3 * k, y + (i % 2 ? -5 : 4) * k);
    await page.mouse.up();
  }
  return { x: pb.x + 545 * k, y: pb.y + 171 * k, pb, k };
}
const shot = async (page, name, at) => {
  const vw = page.viewportSize().width;
  if (vw > 500) { // desktop: the page corner with the writing, its tag and the notes' margin
    const box = await page.getByTestId("pdf-view").boundingBox();
    const y = Math.max(box.y, at.y - 200);
    await page.screenshot({ path: `${out}/${name}.png`, clip: { x: box.x, y, width: box.width, height: Math.min(420, box.y + box.height - y) } });
  } else await page.getByTestId("pdf").screenshot({ path: `${out}/${name}.png` });
};
const tagText = async (page) => clean(await page.getByTestId("pdf-inktag").innerText());

for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tg = `${scheme}_${width}`;
  // HS-U1 reading
  let page = await open(width, scheme, "slow");
  let notes0 = await page.getByTestId("pdf-note").count();
  let at = await write(page);
  await page.getByTestId("pdf-inktag").waitFor({ timeout: 8000 }).catch(() => fail(`${tg}: no Reading tag`));
  if ((await tagText(page)) !== "Reading…") fail(`${tg}: reading tag: ${await tagText(page)}`);
  if ((await page.getByTestId("pdf-note").count()) !== notes0) fail(`${tg}: a card came while reading`);
  const tb = await page.getByTestId("pdf-inktag").boundingBox();
  if (tb.y < at.y) fail(`${tg}: the tag is not under the ink`);
  if (tb.x < at.pb.x - 1 || tb.x + tb.width > at.pb.x + at.pb.width + 1) fail(`${tg}: the tag leaves the page`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tg}: scrolls sideways`);
  await shot(page, `hs_reading_${tg}`, at);
  await page.close();

  // HS-U2 couldn't read → Type it
  page = await open(width, scheme, "cant_read");
  notes0 = await page.getByTestId("pdf-note").count();
  at = await write(page);
  await page.locator("[data-tag=cant_read]").waitFor({ timeout: 8000 }).catch(() => fail(`${tg}: no Couldn't read tag`));
  if ((await tagText(page)) !== "Couldn't read · Type it · Try again") fail(`${tg}: cant tag: ${await tagText(page)}`);
  await shot(page, `hs_cant_${tg}`, at);
  await page.getByTestId("pdf-ink-again").click(); // Try again: reads once more (still can't) → Reading… then the tag again
  await page.locator("[data-tag=cant_read]").waitFor({ timeout: 8000 }).catch(() => fail(`${tg}: Try again lost the tag`));
  await page.getByTestId("pdf-ink-type").click();
  await page.waitForFunction((n) => document.querySelectorAll("[data-testid=pdf-note]").length > n, notes0, { timeout: 5000 }).catch(() => fail(`${tg}: Type it made no card`));
  if (await page.getByTestId("pdf-inktag").count()) fail(`${tg}: the tag stayed beside the card`);
  const typed = page.getByTestId("pdf-note").filter({ has: page.locator("textarea") });
  if (!(await typed.count())) fail(`${tg}: the empty card is not open for typing`);
  else {
    await typed.locator("textarea").fill("Check the pads");
    const txt = clean(await typed.innerText());
    if (txt.includes("Read from your handwriting by the AI")) fail(`${tg}: typed card says the AI read it`);
  }
  if ((await page.locator(".pdfpage .mk polyline").count()) < 3) fail(`${tg}: the ink went (HS-U6)`);
  await page.close();

  // HS-U3 model off → Turn it on opens Models
  page = await open(width, scheme, "no_model");
  at = await write(page);
  await page.locator("[data-tag=model_off]").waitFor({ timeout: 8000 }).catch(() => fail(`${tg}: no waiting tag`));
  if ((await tagText(page)) !== "Waiting for the Photos model · Turn it on") fail(`${tg}: waiting tag: ${await tagText(page)}`);
  await shot(page, `hs_waiting_${tg}`, at);
  await page.getByTestId("pdf-ink-models").click();
  await page.getByTestId("models-screen").waitFor({ timeout: 4000 }).catch(() => fail(`${tg}: Turn it on did not open Models`));
  await page.close();

  // HS-U4 drawing → nothing; HS-U5 right-click → Turn into text → card
  page = await open(width, scheme, "not_writing");
  notes0 = await page.getByTestId("pdf-note").count();
  at = await write(page);
  await page.waitForTimeout(4200); // pause + reading (0.4 s in the preview)
  if (await page.getByTestId("pdf-inktag").count()) fail(`${tg}: a drawing got a tag`);
  if ((await page.getByTestId("pdf-note").count()) !== notes0) fail(`${tg}: a drawing got a card`);
  await page.mouse.click(at.x, at.y, { button: "right" });
  await page.getByTestId("pdf-inkmenu").waitFor({ timeout: 3000 }).catch(() => fail(`${tg}: no ink menu`));
  if (clean(await page.getByTestId("pdf-inkmenu").innerText()) !== "Change colour Aa Turn into text Erase") fail(`${tg}: menu: ${await page.getByTestId("pdf-inkmenu").innerText()}`);
  const mb = await page.getByTestId("pdf-inkmenu").boundingBox();
  if (mb.x + mb.width > width + 1) fail(`${tg}: the menu leaves the screen`);
  await shot(page, `hs_menu_${tg}`, at);
  await page.evaluate(() => localStorage.setItem("sa_ink_preview", ""));
  await page.getByTestId("pdf-ink-turn").click();
  await page.waitForFunction((n) => document.querySelectorAll("[data-testid=pdf-note]").length > n, notes0, { timeout: 6000 }).catch(() => fail(`${tg}: Turn into text made no card`));
  const card = page.getByTestId("pdf-note").filter({ hasText: "Handwritten" }).last();
  if (!clean(await card.innerText()).includes("Check the wind on site before the 7 am lift")) fail(`${tg}: card text`);
  if (await page.getByTestId("pdf-inkmenu").count()) fail(`${tg}: menu stayed open`);
  if ((await page.locator(".pdfpage .mk polyline").count()) < 3) fail(`${tg}: the ink went (HS-U6)`);
  // the menu again on ink that has its card: Turn into text is off; Change colour → red: same strokes, same card, no new reading
  await page.mouse.click(at.x, at.y, { button: "right" });
  if (!(await page.getByTestId("pdf-ink-turn").isDisabled())) fail(`${tg}: Turn into text offered on ink with a card`);
  if ((await page.getByTestId("pdf-ink-colour").locator("button").count()) !== 4) fail(`${tg}: not the Draw tool's 4 colours`);
  if ((await page.getByTestId("pdf-ink-col-blue").getAttribute("aria-checked")) !== "true") fail(`${tg}: the ink's own colour not marked`);
  await shot(page, `hs_colour_${tg}`, at);
  const inkLines = page.locator(".pdfpage .mk").last().locator("polyline");
  const pts0 = await inkLines.evaluateAll((ls) => ls.map((l) => l.getAttribute("points")));
  const cards0 = await page.getByTestId("pdf-note").count();
  await page.getByTestId("pdf-ink-col-red").click();
  if (await page.getByTestId("pdf-inkmenu").count()) fail(`${tg}: menu stayed open after a colour`);
  const after = await inkLines.evaluateAll((ls) => ls.map((l) => [l.getAttribute("points"), l.getAttribute("stroke")]));
  if (JSON.stringify(after.map((a) => a[0])) !== JSON.stringify(pts0)) fail(`${tg}: Change colour moved the strokes`);
  if (!after.every((a) => a[1] === "#dc2626")) fail(`${tg}: the ink is not red: ${after.map((a) => a[1])}`);
  await page.waitForTimeout(3500); // a new reading would show a tag or a second card by now
  if (await page.getByTestId("pdf-inktag").count()) fail(`${tg}: Change colour started a new reading`);
  if ((await page.getByTestId("pdf-note").count()) !== cards0) fail(`${tg}: Change colour changed the cards`);
  await page.mouse.click(at.x, at.y, { button: "right" });
  if ((await page.getByTestId("pdf-ink-col-red").getAttribute("aria-checked")) !== "true") fail(`${tg}: red not marked after the change`);
  await page.keyboard.press("Escape");
  if (await page.getByTestId("pdf-inkmenu").count()) fail(`${tg}: Escape did not close the menu`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "hs: all checks pass");
process.exit(problems ? 1 : 0);
})();
