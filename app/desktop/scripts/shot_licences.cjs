// Ali's A1 + A3 + F1 (OK U1–U9): Settings → About → Open-source licences (grouped, search, one part's text) and the
// Models screen's older-copies line (ask first → Recycle Bin; ?old=big: Windows refuses → second ask → Keep it /
// Delete for good). Light and dark, 1280 and 390. Run with `npx vite` on 1420.
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/\s+/g, " ").trim();
// counts come from the real list the app shows (they grow when a part is added), never typed in by hand
const LIC = require("../public/licences.json").parts;
const N = (k) => LIC.filter((p) => p.kind === k).length;
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`); };
const open = async (scheme, width, q, feat) => {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base + q);
  await page.getByTestId(feat).click();
  await page.setViewportSize({ width, height: 900 });
  await page.waitForTimeout(600);
  return page;
};
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  // U1–U4: About → licences
  let page = await open(scheme, width, "", "feat-settings");
  const about = page.getByTestId("about");
  await about.scrollIntoViewIfNeeded();
  await page.waitForTimeout(300);
  const at = clean(await about.innerText());
  if (!/Super App 0\.1\.0 · made for Ali/.test(at) || !at.includes(`Open-source licences (${LIC.length})`)) fail(`${tag}: about ${at}`);
  await about.screenshot({ path: `${out}/about_${tag}.png` });
  await page.getByTestId("lic-open").click();
  await page.getByTestId("licences").waitFor();
  const heads = await page.locator(".lichead").allInnerTexts();
  if (clean(heads.join(" | ")) !== `▸ AI engine ${N("engine")} | ▸ Screens ${N("screen")} | ▸ Python helpers ${N("python")} | ▸ Skills (Claude format) ${N("skills")} | ▸ App (Rust) ${N("rust")}`) fail(`${tag}: groups ${heads.join(" | ")}`);
  if (await page.locator(".licrow").count()) fail(`${tag}: a group is open before pressing`);
  await page.locator(".lichead", { hasText: "Python helpers" }).click();
  if ((await page.locator(".licrow").count()) !== N("python")) fail(`${tag}: python group rows`);
  await sideways(page, tag + " list");
  await page.screenshot({ path: `${out}/licences_list_${tag}.png` });
  await page.getByTestId("lic-search").fill("  SHORT‏cut ");
  const found = clean(await page.getByTestId("licences").innerText());
  if (!found.includes("tauri-plugin-global-shortcut") || !found.includes(`1 of ${N("rust")}`) || !found.includes("1 part found")) fail(`${tag}: search ${found}`);
  if ((await page.locator(".licgroup").count()) !== 1) fail(`${tag}: groups with no match shown`);
  if ((await page.locator(".lic mark").count()) < 1) fail(`${tag}: no highlight`);
  await page.screenshot({ path: `${out}/licences_search_${tag}.png` });
  await page.locator(".licrow").first().click();
  const pt = clean(await page.getByTestId("lic-part").innerText());
  if (!pt.includes("tauri-plugin-global-shortcut 2.4.1") || !/Permission is hereby granted|Apache License/.test(pt)) fail(`${tag}: part ${pt.slice(0, 200)}`);
  await sideways(page, tag + " part");
  await page.screenshot({ path: `${out}/licences_part_${tag}.png` });
  await page.close();
  // U6, U7, U9: the line → ask → moved
  page = await open(scheme, width, "", "feat-models");
  const line = page.getByTestId("old-copies");
  await line.scrollIntoViewIfNeeded();
  if (clean(await line.innerText()) !== "📦 Older copies kept aside: 66.4 GB (1 model) Free this space…") fail(`${tag}: line ${await line.innerText()}`);
  await page.getByTestId("old-free").click();
  const ask = clean(await page.getByTestId("old-ask").innerText());
  if (!ask.includes("Move the older copy to the Recycle Bin?") || !ask.includes("66.4 GB · set aside 2026-12-07") || !ask.includes("The model you use now is not touched")) fail(`${tag}: ask ${ask}`);
  await page.getByTestId("old-ask").scrollIntoViewIfNeeded();
  await sideways(page, tag + " ask");
  await page.getByTestId("old-ask").screenshot({ path: `${out}/oldcopy_ask_${tag}.png` });
  await page.getByTestId("old-move").click();
  await page.getByTestId("old-note").waitFor();
  if (clean(await page.getByTestId("old-note").innerText()) !== "✓ 66.4 GB moved to the Recycle Bin. You can restore it from there until you empty it.") fail(`${tag}: moved note`);
  if (await page.getByTestId("old-copies").count()) fail(`${tag}: line still there after moving`);
  await page.getByTestId("old-note").screenshot({ path: `${out}/oldcopy_moved_${tag}.png` });
  await page.close();
  // U8: Windows refuses → second ask; Keep it changes nothing
  page = await open(scheme, width, "?old=big", "feat-models");
  await page.getByTestId("old-free").click();
  await page.getByTestId("old-move").click();
  const big = page.getByTestId("old-big");
  await big.waitFor();
  const bt = clean(await big.innerText());
  if (!bt.includes("Too big for the Recycle Bin") || !bt.includes("nothing was deleted") || !bt.includes("Delete 66.4 GB for good")) fail(`${tag}: big ${bt}`);
  await big.scrollIntoViewIfNeeded();
  await big.screenshot({ path: `${out}/oldcopy_toobig_${tag}.png` });
  await page.getByTestId("old-keep").click();
  if (clean(await page.getByTestId("old-copies").innerText()).indexOf("66.4 GB") < 0) fail(`${tag}: Keep it lost the copy`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problems` : "all pass");
process.exit(problems ? 1 : 0);
})();
