// Settings → Phone link (U1, U3, U4, Ali's OK 2026-12-08): off → Turn on → ready → Pair a phone → QR + code →
// the phone asks with 4 emojis → Allow → paired list → Remove… asks first. Light + dark, 1280 and 390 wide.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_phone.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); } catch {} });
  await page.goto(base);
  await page.getByTestId("feat-settings").click();
  const sec = page.getByTestId("set-phone");
  await sec.waitFor();
  // the narrow check: open Settings at full size, then make the window phone-wide
  await page.setViewportSize({ width, height: 900 });
  const shot = async (name) => { await page.waitForTimeout(150); await sec.screenshot({ path: `${out}/phone_${name}_${scheme}_${width}.png` }); };
  const wide = async (where) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${width}/${scheme} ${where}: scrolls sideways`); };
  if (!(await sec.innerText()).includes("Phone link is off")) fail("off line missing");
  await shot("off");
  await page.getByTestId("phone-turn-on").click();
  await page.getByTestId("phone-ready").waitFor();
  if (!(await page.getByTestId("phone-ready").innerText()).includes("Wi-Fi at home, tunnel away")) fail("ready line");
  await page.getByTestId("phone-win").locator("summary").click();
  if (!(await page.getByTestId("phone-win").innerText()).includes("Private networks")) fail("Windows steps");
  await shot("ready");
  await page.getByTestId("phone-pair").click();
  await page.getByTestId("phone-qr").waitFor();
  if ((await page.getByTestId("phone-code").innerText()).trim() !== "482 913") fail("code");
  if (!/New code in \d+ s/.test(await page.getByTestId("phone-code-left").innerText())) fail("countdown");
  await shot("pair");
  await wide("pair");
  await page.getByTestId("phone-asking").waitFor({ timeout: 5000 });
  if ((await page.getByTestId("phone-emojis").innerText()).replace(/\s+/g, " ").trim() !== "🐪 ⚓ 🌙 🔑") fail("emojis: " + await page.getByTestId("phone-emojis").innerText());
  if (!(await page.getByTestId("phone-asking").innerText()).includes("Ali's Honor wants to connect")) fail("asking line");
  if (await page.getByTestId("phone-device").count() !== 0) fail("paired before Allow");
  await shot("ask");
  await wide("ask");
  await page.getByTestId("phone-allow").click();
  await page.getByTestId("phone-device").waitFor();
  if (!(await page.getByTestId("phone-device").innerText()).includes("Ali's Honor")) fail("device row");
  await shot("paired");
  await page.getByTestId("phone-remove").click();
  if (!(await page.getByTestId("phone-remove-ask").innerText()).includes("Remove Ali's Honor?")) fail("remove asks first");
  await shot("remove");
  await page.getByTestId("phone-remove-yes").click();
  await page.getByTestId("phone-none").waitFor();
  await wide("end");
  // PF6: Arrived from the phone: the photos batch (its report), two files, three voice notes; Open · Add to library · Save
  const rows = page.getByTestId("phone-arrived");
  if ((await rows.count()) !== 6) fail(`arrived rows: ${await rows.count()}`);
  const first = await rows.first().innerText();
  if (!first.includes("6 photos · Ahmadi GC-15 · 3.1 MB") || !first.includes("Site report made: 2026-12-08 Ahmadi GC-15 report.pdf")) fail("photos row: " + first);
  for (const id of ["arr-open", "arr-folder", "arr-save"]) if (!(await rows.first().getByTestId(id).count())) fail(`photos row has no ${id}`);
  if (!(await rows.nth(1).getByTestId("arr-lib").count())) fail("the permit (PDF) can't go to a library");
  if (await rows.nth(2).getByTestId("arr-lib").count()) fail("a photo offered to a library");
  await rows.nth(1).getByTestId("arr-lib").click();
  if (!(await rows.nth(1).getByTestId("arr-libpick").count())) fail("library picker");
  await rows.first().scrollIntoViewIfNeeded();
  await page.waitForTimeout(150);
  await rows.first().evaluate((e) => e.parentElement.scrollIntoView({ block: "end" }));
  await sec.screenshot({ path: `${out}/phone_arrived_${scheme}_${width}.png` });
  await page.close();
}
// U4: the status bar says "Phone: tunnel" / "Phone: Wi-Fi" while the phone was heard from lately; nothing before
for (const scheme of ["light", "dark"]) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); } catch {} });
  await page.goto(base);
  await page.getByTestId("status-bar").waitFor();
  if (await page.getByTestId("phone-bar").count()) fail(`${scheme}: phone shown with no phone`);
  for (const way of ["tunnel", "wifi"]) {
    await page.goto(base + "?phoneway=" + way);
    await page.getByTestId("phone-bar").waitFor();
    const txt = await page.getByTestId("phone-bar").innerText();
    if (!txt.includes(way === "wifi" ? "Phone: Wi-Fi" : "Phone: tunnel")) fail(`${scheme}: bar says ${txt}`);
    await page.getByTestId("status-bar").screenshot({ path: `${out}/phone_bar_${way}_${scheme}.png` });
  }
  // a narrow window (Ali: "do what u see best", 2026-12-09): engine + phone stay whole; memory, models, mode and
  // version step aside
  await page.setViewportSize({ width: 390, height: 800 });
  await page.waitForTimeout(150);
  const box = await page.getByTestId("phone-bar").boundingBox();
  if (!box || box.x + box.width > 390) fail(`${scheme} 390: phone item cut off (${JSON.stringify(box)})`);
  if (await page.getByTestId("status-mode").isVisible()) fail(`${scheme} 390: details still shown`);
  // one line: every item as tall as one line of text (a wrapped "Phone: / Wi-Fi" was missed at first)
  const tall = await page.getByTestId("status-bar").evaluate((bar) => [...bar.children].filter((c) => c.offsetParent).map((c) => [c.textContent, c.getBoundingClientRect().height]));
  for (const [what, h] of tall) if (h > 24) fail(`${scheme} 390: "${what}" wraps (${h}px)`);
  if (!(await page.getByTestId("status-bar").innerText()).includes("Phone: Wi-Fi")) fail(`${scheme} 390: phone text`);
  await page.getByTestId("status-bar").screenshot({ path: `${out}/status_bar_narrow_${scheme}.png` });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.waitForTimeout(150);
  if (!(await page.getByTestId("status-mode").isVisible())) fail(`${scheme} 1280: details hidden on a wide window`);
  // Ali's PX13 (2026-12-10): at ~1140×714 "Engine / ready" wrapped and the bar sat below the window. Every size, every
  // item one line, the whole bar inside the window, and nothing pushes it down.
  for (const [w, h] of [[1920, 1080], [1280, 800], [1143, 714], [990, 640], [800, 600], [761, 520], [600, 480], [390, 800]]) {
    await page.setViewportSize({ width: w, height: h });
    await page.waitForTimeout(150);
    const r = await page.getByTestId("status-bar").evaluate((bar) => ({
      bottom: bar.getBoundingClientRect().bottom, right: bar.getBoundingClientRect().right,
      kids: [...bar.children].filter((c) => c.offsetParent).map((c) => [c.textContent, c.getBoundingClientRect().height, c.getBoundingClientRect().right]),
    }));
    if (r.bottom > h + 0.5) fail(`${scheme} ${w}×${h}: status bar below the window (${r.bottom})`);
    for (const [what, kh, right] of r.kids) {
      if (kh > 24) fail(`${scheme} ${w}×${h}: "${what}" wraps (${kh}px)`);
      if (right > w + 0.5) fail(`${scheme} ${w}×${h}: "${what}" cut off at the right`);
    }
    if (w >= 990 && !(await page.getByTestId("status-mode").isVisible())) fail(`${scheme} ${w}: details hidden with room for them`);
  }
  await page.setViewportSize({ width: 1143, height: 714 });
  await page.waitForTimeout(150);
  await page.getByTestId("status-bar").screenshot({ path: `${out}/status_bar_px13_${scheme}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "phone link screens: all checks pass");
process.exit(problems ? 1 : 0);
})();
