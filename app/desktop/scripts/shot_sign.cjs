// ✍ Sign documents (Ali's OK'd combined page SD1–SD6, 2026-12-09): Sign → the signature line is found and Ali is
// asked "Put it there?"; a drawn signature is kept (last used first) and put there; it is dragged and resized; the
// record tick shows (off); the permit signed here opens with the green "Same as signed" line and its signing record;
// the quote changed after signing opens with the coral line and "Open the signed copy"; PDF → Check PDFs lists three
// files. Preview stand-ins only. English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_sign.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`); };
const rectOf = (page) => page.evaluate(() => { const i = document.querySelector(".pdfmarks image.mk"); return i ? ["x", "y", "width", "height"].map((a) => Number(i.getAttribute(a))) : null; });
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ${e.message}`));
  page.on("console", (m) => { if (m.type() === "error") fail(`${tag}: console: ${m.text()}`); });
  page.on("dialog", (d) => d.accept());
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByRole("button", { name: "All", exact: true }).click().catch(() => {});
  await page.getByTestId("feat-pdf").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("pdf-empty").waitFor();

  // SD5 first (from the empty screen): three files, each matched
  await page.getByTestId("sg-check-open").click();
  for (let i = 0; i < 3; i++) { await page.getByTestId("sg-check-pick").click(); await page.waitForTimeout(60); }
  const states = await page.getByTestId("sg-check-row").evaluateAll((rs) => rs.map((r) => r.getAttribute("data-state")));
  if (JSON.stringify([...states].sort()) !== JSON.stringify(["changed", "not_signed", "same"])) fail(`${tag}: check rows ${states}`);
  const rows = clean(await page.getByTestId("sg-check").innerText());
  for (const w of ["Same as signed (08-12-2026)", "Changed after signing: page 1", "Not one you signed in this app."]) if (!rows.includes(w)) fail(`${tag}: check misses "${w}": ${rows}`);
  await sideways(page, tag);
  await page.getByTestId("pdf").screenshot({ path: `${out}/sign_check_${tag}.png` });
  await page.getByTestId("sg-check").getByRole("button", { name: "Dismiss" }).click().catch(() => page.getByTestId("sg-check").locator("button.link").first().click());

  // open the manual (not signed: no line), then the permit (signed here, same) and the quote (changed after signing)
  await page.getByTestId("pdf-open").click();
  await page.locator(".pdfpage img").first().waitFor();
  if (await page.getByTestId("sg-line").count()) fail(`${tag}: a line on a PDF that was never signed`);
  await page.getByTestId("pdf-open-tab").click();
  await page.getByTestId("sg-line").waitFor();
  const same = clean(await page.getByTestId("sg-line").innerText());
  if (!same.startsWith("✓ Same as signed (08-12-2026)")) fail(`${tag}: permit line: ${same}`);
  if (await page.getByTestId("sg-open-signed").count()) fail(`${tag}: "open the signed copy" on the signed copy itself`);
  await page.getByTestId("sg-record").click();
  const rec = clean(await page.getByTestId("sg-record-table").innerText());
  for (const w of ["Created", "Signed", "Checked", "2026-12-08 10:41"]) if (!rec.includes(w)) fail(`${tag}: record misses ${w}: ${rec}`);
  await page.locator(".pdfpage img").first().waitFor();
  await page.getByTestId("pdf").screenshot({ path: `${out}/sign_same_${tag}.png` });

  // SD1 + SD2: Sign → the line is found, Ali is asked; a drawn signature is kept, then put there
  await page.getByTestId("pdf-tool-sign").click();
  await page.getByTestId("sg-spot").getByTestId("sg-put").waitFor();
  const ask = clean(await page.getByTestId("sg-spot").innerText());
  if (!ask.includes("Signature line found on page 1")) fail(`${tag}: ask: ${ask}`);
  const law = clean(await page.getByTestId("sg-law").innerText());
  if (!law.includes("For a fully binding e-signature in Egypt, use a licensed provider.")) fail(`${tag}: law line: ${law}`);
  const pad = page.getByTestId("pdf-signpad");
  await pad.scrollIntoViewIfNeeded();
  const b = await pad.boundingBox();
  await page.mouse.move(b.x + b.width * 0.1, b.y + b.height * 0.7);
  await page.mouse.down();
  for (const [x, y] of [[0.25, 0.25], [0.4, 0.75], [0.55, 0.3], [0.7, 0.7], [0.9, 0.35]]) await page.mouse.move(b.x + b.width * x, b.y + b.height * y, { steps: 5 });
  await page.mouse.up();
  await page.getByTestId("pdf-sign-use").click();
  if ((await page.getByTestId("sg-list").locator(".savedsign").count()) !== 1) fail(`${tag}: signature not kept`);
  if (await page.locator(".pdfmarks image.mk").count()) fail(`${tag}: placed before Ali said where`);
  await page.getByTestId("sg-put").click();
  await page.locator(".pdfmarks image.mk").waitFor({ state: "attached" });
  const r0 = await rectOf(page);
  if (!r0 || r0[0] < 595 - 230 - 1 || r0[0] + r0[2] > 595 - 80 + 1) fail(`${tag}: not in the spot: ${r0}`);
  if (!(await page.getByTestId("sg-tick").count())) fail(`${tag}: no record tick`);
  if (await page.getByTestId("sg-tick").locator("input").isChecked()) fail(`${tag}: record tick is on by default`);
  // drag it (with Sign on, its box and corner show)
  await page.getByTestId("pdf-tool-sign").click();
  const pg = page.locator(".pdfpage").first();
  const k = (await pg.boundingBox()).width / 595;
  // scroll the signature to the middle of the page view, as Ali would, then use where it is on the screen
  const show = () => page.locator(".pdfmarks image.mk").evaluate((e) => e.scrollIntoView({ block: "center", inline: "center" }));
  await show();
  const at = async (x, y) => { const p = await pg.boundingBox(); return [p.x + x * k, p.y + y * k]; };
  let [sx, sy] = await at(r0[0] + r0[2] / 2, r0[1] + r0[3] / 2);
  await page.mouse.move(sx, sy); await page.mouse.down(); await page.mouse.move(sx - 60 * k, sy - 30 * k, { steps: 6 }); await page.mouse.up();
  const r1 = await rectOf(page);
  if (Math.abs(r1[0] - (r0[0] - 60)) > 1.5 || Math.abs(r1[1] - (r0[1] - 30)) > 1.5) fail(`${tag}: drag: ${r0} → ${r1}`);
  // resize by the corner: same shape
  await show();
  [sx, sy] = await at(r1[0] + r1[2] - 1, r1[1] + r1[3] - 1);
  await page.mouse.move(sx, sy); await page.mouse.down(); await page.mouse.move(sx + 40 * k, sy + 5 * k, { steps: 6 }); await page.mouse.up();
  const r2 = await rectOf(page);
  if (Math.abs(r2[2] - (r1[2] + 40)) > 1.5 || Math.abs(r2[2] / r2[3] - r1[2] / r1[3]) > 0.02) fail(`${tag}: resize: ${r1} → ${r2}`);
  if (await page.locator(".pdfmarks image.mk").count() !== 1) fail(`${tag}: dragging added a signature`);
  // Save at once (inside the half second the change waits to be kept): the copy must have the signature
  // (found 2026-12-09: it was saved without it)
  await page.getByTestId("pdf-save").click();
  await page.getByTestId("pdf-done").waitFor();
  const done = clean(await page.getByTestId("pdf-done").innerText());
  if (!done.includes("Signed copy saved: KOC permit (signed).pdf")) fail(`${tag}: save right after a change: ${done}`);
  await sideways(page, tag);
  await page.getByTestId("pdf").screenshot({ path: `${out}/sign_placed_${tag}.png` });
  await page.getByTestId("pdf-tool-sign").click();

  // SD1: typed
  await page.getByTestId("pdf-tool-sign").click();
  await page.getByTestId("sg-how-type").click();
  await page.getByTestId("sg-type").fill("Ali Dibiky");
  await page.getByTestId("sg-keep").click();
  const kept = await page.getByTestId("sg-list").locator(".savedsign").count();
  if (kept !== 2) fail(`${tag}: kept ${kept}`);
  if (!clean(await page.getByTestId("sg-list").locator(".savedsign").first().innerText()).includes("Type")) fail(`${tag}: last used is not first`);
  if (width === 1280) await page.getByTestId("pdf-panel-sign").screenshot({ path: `${out}/sign_panel_${tag}.png` });
  await page.getByTestId("pdf-tool-sign").click();


  // SD4 coral: the quote changed after signing
  await page.getByTestId("pdf-open-tab").click();
  await page.locator('[data-testid="sg-line"][data-state="changed"]').waitFor();
  const ch = clean(await page.getByTestId("sg-line").innerText());
  if (!ch.startsWith("⚠ Changed after signing: page 1")) fail(`${tag}: quote line: ${ch}`);
  if (!(await page.getByTestId("sg-open-signed").count())) fail(`${tag}: no "Open the signed copy"`);
  await page.locator(".pdfpage img").first().waitFor();
  await page.getByTestId("pdf").screenshot({ path: `${out}/sign_changed_${tag}.png` });
  await page.close();
}
// SD1 on the phone: Files → draw the signature → Send to laptop (it goes as a picture, like any file)
for (const scheme of ["light", "dark"]) {
  const tag = `phone_${scheme}_390`;
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ${e.message}`));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base + "?phone");
  await page.getByTestId("mobile").waitFor();
  await page.getByTestId("mb-tile-files").click();
  const before = await page.getByTestId("mb-fileout").count();
  const pad = page.getByTestId("mb-sign").locator("canvas");
  const b = await pad.boundingBox();
  await page.mouse.move(b.x + 30, b.y + b.height * 0.7); await page.mouse.down();
  for (const [x, y] of [[0.3, 0.2], [0.5, 0.8], [0.7, 0.3], [0.92, 0.6]]) await page.mouse.move(b.x + b.width * x, b.y + b.height * y, { steps: 5 });
  await page.mouse.up();
  await page.getByTestId("mb-sign-send").click();
  await page.getByTestId("mb-sign").getByRole("status").waitFor();
  if ((await page.getByTestId("mb-fileout").count()) !== before + 1) fail(`${tag}: the signature was not sent as a file`);
  if (!(await page.getByTestId("mb-files").innerText()).includes("Signature ")) fail(`${tag}: no "Signature …png" row`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("mb-sign").screenshot({ path: `${out}/sign_phone_${scheme}_390.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "sign: all checks passed (light + dark, 1280 + 390)");
process.exit(problems ? 1 : 0);
})();
