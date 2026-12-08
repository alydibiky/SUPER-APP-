// 📄 PDF screen (Ali's picks R5 W5 N5 E4 C3 C4, combined page OK'd 2026-12-07): Edge-like tabs and toolbar in Edge's
// order, the manual opened again with its 3 notes beside their sentences and the highlight restored, a note added by
// tapping a sentence, a highlight, Erase, the permit's boxes filled, Search, Organise, Convert scores, Save → a new copy,
// then "Also add my notes to a library…" (asked first; Task 11).
// Preview stand-ins only. English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_pdf_app.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`); };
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
  await page.getByTestId("pdf-empty").waitFor();
  if (width === 1280) await page.getByTestId("pdf").screenshot({ path: `${out}/pdf_empty_${tag}.png` });

  // S1 + S4: the manual opens again with everything where it was left
  await page.getByTestId("pdf-open").click();
  await page.getByTestId("pdf-restored").waitFor();
  const restored = clean(await page.getByTestId("pdf-restored").innerText());
  if (!restored.includes("restored 3 notes, 1 highlight from 07-12-2026")) fail(`${tag}: restored: ${restored}`);
  // Edge's order (by each button's name: a narrower window shows some as icons only, their names on hover)
  const names = await page.getByTestId("pdf-bar").locator("button").evaluateAll((bs) => bs.map((b) => b.getAttribute("title") || b.getAttribute("aria-label") || ""));
  const order = ["Contents", "Search", "Zoom out", "Zoom in", "Rotate", "Page view", "Highlight", "Draw", "Erase", "Add text", "Fill", "Sign", "Note", "Ask the chat", "Organise", "Convert", "Ctrl + S", "More"];
  const seen = names.map((n) => order.findIndex((o) => n.startsWith(o))).filter((i) => i >= 0);
  if (JSON.stringify(seen) !== JSON.stringify(order.map((_, i) => i))) fail(`${tag}: toolbar order: ${names.join(" | ")}`);
  await page.locator(".pdfpage img").first().waitFor();
  // Task 12: the manual opened like a large PDF (page 2 not read yet); its sentences come in while reading
  await page.waitForFunction(() => [...document.querySelectorAll('[data-testid="pdf-page"]')].every((e) => e.getAttribute("data-read") === "1"), null, { timeout: 5000 })
    .catch(() => fail(`${tag}: a page's sentences were never read`));
  const notes = page.getByTestId("pdf-note");
  if ((await notes.count()) !== 3) fail(`${tag}: ${await notes.count()} notes`);
  if (width === 1280) {
    // N5: each card beside its sentence, in order, never overlapping
    const tops = [];
    for (let i = 0; i < 3; i++) { const b = await notes.nth(i).boundingBox(); tops.push([b.y, b.y + b.height]); }
    for (let i = 1; i < 3; i++) if (tops[i][0] < tops[i - 1][1]) fail(`${tag}: notes overlap ${JSON.stringify(tops)}`);
    const pageBox = await page.locator(".pdfpage").first().boundingBox();
    const laneBox = await page.getByTestId("pdf-lane").first().boundingBox();
    if (laneBox.x < pageBox.x + pageBox.width) fail(`${tag}: the lane covers the page`);
  } else if ((await page.getByTestId("pdf-under").count()) !== 1) fail(`${tag}: phone notes are not under the sentences`);
  if (!clean(await notes.nth(1).innerText()).includes("الأرض طرية")) fail(`${tag}: Arabic note: ${await notes.nth(1).innerText()}`);
  await sideways(page, tag);
  await page.getByTestId("pdf").screenshot({ path: `${out}/pdf_reader_${tag}.png` });

  // a new note: tap a sentence with Note on (desktop; on the phone the bar shows the same button without its label)
  await page.getByTestId("pdf-tool-note").click();
  const pg = page.locator(".pdfpage").first();
  const pb = await pg.boundingBox();
  const k = pb.width / 595;
  await page.mouse.click(pb.x + 120 * k, pb.y + (120 + 6) * k); // "Before every lift, check the counterweight…"
  const ta = page.locator(".pdfnote.edit textarea");
  await ta.waitFor();
  await ta.fill("Counterweight checked by Hany at 06:40");
  await page.locator(".pdfnote.edit").getByRole("button", { name: "Done" }).click();
  if ((await notes.count()) !== 4) fail(`${tag}: note not added (${await notes.count()})`);

  // highlight by dragging over a line, then erase it
  await page.getByTestId("pdf-tool-highlight").click();
  await page.getByTestId("pdf-view").evaluate((e) => { e.scrollTop = 0; }); // typing the note scrolled it into view
  const pb2 = await pg.boundingBox(); // the "restored" line closed at the first change: the page moved up
  await page.mouse.move(pb2.x + 80 * k, pb2.y + 400 * k);
  await page.mouse.down(); await page.mouse.move(pb2.x + 300 * k, pb2.y + 402 * k, { steps: 4 }); await page.mouse.up();
  const hl = await page.locator(".pdfmarks .mk").count();
  await page.getByTestId("pdf-tool-erase").click();
  const pb3 = await pg.boundingBox(); // the colour swatches went away with Highlight: the bar may be shorter
  await page.mouse.click(pb3.x + 150 * k, pb3.y + 401 * k);
  if ((await page.locator(".pdfmarks .mk").count()) !== hl - 1) fail(`${tag}: erase`);
  await page.getByTestId("pdf-tool-erase").click();

  // Search (Ctrl + F)
  await page.keyboard.press("Control+f");
  await page.getByTestId("pdf-q").fill("outrigger");
  await page.getByTestId("pdf-q").press("Enter");
  const hits = clean(await page.getByTestId("pdf-hits").innerText());
  if (hits !== "4 found") fail(`${tag}: search: ${hits}`);
  if ((await page.locator(".pdfmarks .hit").count()) < 1) fail(`${tag}: no search marks`);
  await page.getByTestId("pdf").screenshot({ path: `${out}/pdf_search_${tag}.png` });

  // Save (Ctrl + S) → a new copy, the original unchanged
  await page.keyboard.press("Control+s");
  const done = clean(await page.getByTestId("pdf-done").innerText());
  if (!done.includes("Saved as a new copy: Documents\\Super App\\PDF\\Operating manual (edited).pdf. The original is unchanged.")) fail(`${tag}: save: ${done}`);

  // Task 11 (S4/U8): Save → "Also add my notes to a library…", asked first, nothing added before "Add to library"
  await page.getByTestId("pdf-lib-offer").click();
  const ask = page.getByTestId("pdf-lib-ask");
  await ask.waitFor();
  const askText = clean(await ask.innerText());
  if (!askText.includes("4 notes from “Operating manual.pdf” go into the library, each with its sentence and page")) fail(`${tag}: library ask: ${askText}`);
  const libs = await page.getByTestId("pdf-lib-pick").locator("option").allInnerTexts();
  if (libs.join("|") !== "History|Fiqh|Crane manuals|Architecture|Design") fail(`${tag}: libraries: ${libs.join("|")}`);
  await ask.getByRole("button", { name: "Not now" }).click();
  if (await ask.count()) fail(`${tag}: "Not now" left the question open`);
  if (!clean(await page.getByTestId("pdf-done").innerText()).includes("Saved as a new copy")) fail(`${tag}: "Not now" changed the result line`);
  await page.getByTestId("pdf-lib-offer").click();
  await page.getByTestId("pdf-lib-pick").selectOption({ label: "Crane manuals" });
  await page.getByTestId("pdf").screenshot({ path: `${out}/pdf_notes_library_${tag}.png` });
  await page.getByTestId("pdf-lib-add").click();
  const added = clean(await page.getByTestId("pdf-done").innerText());
  if (!added.includes("Added 4 notes to 📚 Crane manuals as “Operating manual (my notes)”. Ask the chat and it cites them by page.")) fail(`${tag}: library added: ${added}`);
  if (await page.getByTestId("pdf-lib-ask").count()) fail(`${tag}: library question still open`);
  await sideways(page, tag);

  // S2: the permit's boxes
  await page.getByTestId("pdf-open-tab").click();
  await page.locator('[data-field="loc"]').waitFor();
  if ((await page.getByTestId("pdf-tab").count()) !== 2) fail(`${tag}: tabs`);
  await page.getByTestId("pdf-fill").click();
  const focused = await page.evaluate(() => document.activeElement?.getAttribute("data-field"));
  if (focused !== "loc") fail(`${tag}: Fill went to ${focused}`);
  await page.keyboard.type("Ahmadi GC-15");
  await page.locator('[data-field="eq"]').fill("100 t mobile crane");
  await page.locator(".pdfpage img").first().waitFor();
  await page.getByTestId("pdf").screenshot({ path: `${out}/pdf_fill_${tag}.png` });

  // S5 + S6 on the quote
  await page.getByTestId("pdf-open-tab").click();
  await page.getByTestId("pdf-bar").waitFor();
  await page.locator(".pdfpage img").first().waitFor();
  if (width === 1280) await page.getByTestId("pdf-btn-organise").click();
  else { await page.getByTestId("pdf-more").click(); await page.locator(".menu .mi.organise").click(); }
  await page.getByTestId("pdf-thumb").nth(1).waitFor();
  await page.getByTestId("pdf-thumb").nth(1).click();
  await page.getByRole("button", { name: "Move earlier" }).click();
  await page.getByTestId("pdf-pages-save").click();
  const made = clean(await page.getByTestId("pdf-done").innerText());
  if (!made.includes("Made Q-2026-114 (pages).pdf")) fail(`${tag}: organise: ${made}`);
  await page.getByTestId("pdf").screenshot({ path: `${out}/pdf_organise_${tag}.png` });
  if (width === 1280) await page.getByTestId("pdf-btn-convert").click();
  else { await page.getByTestId("pdf-more").click(); await page.locator(".menu .mi.convert").click(); }
  await page.getByTestId("pdf-to-word").click();
  const score = clean(await page.getByTestId("pdf-word-score").innerText());
  if (!score.startsWith("✓ Same layout · 100 % of lines in place · checked 2 times")) fail(`${tag}: word: ${score}`);
  await page.getByTestId("pdf-to-excel").click();
  const xl = clean(await page.getByTestId("pdf-excel-check").innerText());
  if (xl !== "1 table, 4 formulas. ✓ LibreOffice worked out every formula: all 12 numbers match the PDF.") fail(`${tag}: excel: ${xl}`);
  await sideways(page, tag);
  await page.getByTestId("pdf").screenshot({ path: `${out}/pdf_convert_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problems` : "pdf screen: all checks passed");
process.exit(problems ? 1 : 0);
})();
