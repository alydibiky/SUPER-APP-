// Screen helper (SC1 + SC2, Ali's OK): the sidebar page; the helper window (?screen, a drawn sample screen): draw a
// box → ask → the answer; "Where do I click?" → "free space on C:" → the marked place + arrow. Light/dark, 1280/390.
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/", out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch(); let problems = 0; const fail = (m) => { problems++; console.error(m); };
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base + "?screen");
  await page.getByTestId("screen-helper").waitFor();
  const pic = page.getByTestId("sc-pic"); const b = await pic.boundingBox();
  await page.mouse.move(b.x + b.width * 0.34, b.y + 0.79 * b.width * 0.625); await page.mouse.down();
  await page.mouse.move(b.x + b.width * 0.8, b.y + 0.86 * b.width * 0.625, { steps: 5 }); await page.mouse.up();
  await page.getByTestId("sc-q").fill("What does this mean?"); await page.getByTestId("sc-go").click();
  await page.getByTestId("sc-ans").waitFor();
  if (!/almost full/.test(await page.getByTestId("sc-ans").innerText())) fail(`${tag}: answer`);
  await page.screenshot({ path: `${out}/screen_ask_${tag}.png` });
  await page.getByTestId("sc-mode-where").click();
  await page.getByTestId("sc-q").fill("free space on C:"); await page.getByTestId("sc-go").click();
  await page.getByTestId("sc-target").waitFor();
  await page.screenshot({ path: `${out}/screen_where_${tag}.png` });
  await page.goto(base); 
  if (width === 1280) { await page.getByTestId("feat-screen").click(); await page.getByTestId("screen-page").waitFor(); }
  await page.close();
}
await browser.close();
if (problems) { console.error(problems + " problem(s)"); process.exit(1); }
console.log("Screen helper screenshots OK");
})();
