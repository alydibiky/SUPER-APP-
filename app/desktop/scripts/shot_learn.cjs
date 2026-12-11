// Learn (LN-U1–U6, Ali's OK): the morning card on the main screen → Start → the lessons path; a whole lesson (5 new
// words, then pick / order / type / match, graded by code; "almost" without Turkish letters) → 5 words added; My
// cards: save anything → the AI's card → saved, a second time refused; search by tag; Practice: flip, the 4 buttons
// say 1 min · 5½ min · 10 min · 8 days for a new card. Light/dark, 1280/390, no sideways scroll.
// Usage: npx vite (port 1420), then node scripts/shot_learn.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/\s+/g, " ").trim();
const sideways = (page) => page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1);
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); localStorage.setItem("sa_pv_learn_morning", "1"); } catch {} }, scheme);
  await page.goto(base);
  await page.getByRole("button", { name: "Chat", exact: true }).first().click(); // the main screen
  await page.setViewportSize({ width, height: 900 });
  // the morning card
  const mc = page.getByTestId("ln-morning");
  await mc.waitFor();
  const mt = clean(await mc.innerText());
  if (!mt.includes("Turkish: 3 cards today (2 new + 1 review)") || !mt.includes("4 days in a row")) fail(`${tag}: morning ${mt}`);
  await mc.screenshot({ path: `${out}/learn_morning_${tag}.png` });
  await page.getByTestId("ln-morning-start").click();
  await page.getByTestId("learn").waitFor();
  if (!clean(await page.getByTestId("ln-today").innerText()).includes("2 new + 1 review = 3")) fail(`${tag}: today line`);
  if ((await page.locator('[data-testid^="ln-lesson-"]').count()) !== 4) fail(`${tag}: not 4 lessons`);
  if (await sideways(page)) fail(`${tag}: path scrolls sideways`);
  await page.screenshot({ path: `${out}/learn_path_${tag}.png` });
  // a whole lesson
  await page.getByTestId("ln-lesson-tr-greetings-1").click();
  for (let i = 0; i < 5; i++) { await page.getByTestId("ln-word").waitFor(); if (i === 0) await page.getByTestId("ln-player").screenshot({ path: `${out}/learn_word_${tag}.png` }); await page.getByTestId("ln-gotit").click(); }
  // pick
  await page.getByRole("button", { name: "hello", exact: true }).click(); await page.getByTestId("ln-check").click();
  if (!/Right/.test(await page.getByTestId("ln-fb").innerText())) fail(`${tag}: pick not right`);
  await page.getByTestId("ln-next").click();
  // order: Merhaba, nasılsın?
  await page.getByTestId("ln-tok-1").click(); await page.getByTestId("ln-tok-0").click(); await page.getByTestId("ln-check").click();
  if (!/Right/.test(await page.getByTestId("ln-fb").innerText())) fail(`${tag}: order not right`);
  await page.getByTestId("ln-next").click();
  // type without Turkish letters → almost
  await page.getByTestId("ln-typein").fill("tesekkur ederim"); await page.getByTestId("ln-check").click();
  const fb = clean(await page.getByTestId("ln-fb").innerText());
  if (!/Almost/.test(fb) || !fb.includes("teşekkür ederim")) fail(`${tag}: almost ${fb}`);
  await page.getByTestId("ln-player").screenshot({ path: `${out}/learn_almost_${tag}.png` });
  await page.getByTestId("ln-next").click();
  // match
  const pairs = { merhaba: "hello", "hoşça kal": "goodbye", "günaydın": "good morning" };
  for (const [a, b] of Object.entries(pairs)) { await page.getByRole("button", { name: a, exact: true }).click(); await page.getByRole("button", { name: b, exact: true }).click(); }
  if (!/Right/.test(await page.getByTestId("ln-fb").innerText())) fail(`${tag}: match not right`);
  await page.getByTestId("ln-next").click();
  await page.getByTestId("ln-done").waitFor();
  const done = clean(await page.getByTestId("ln-done").innerText());
  if (!done.includes("4 of 4") || !done.includes("5 new words added")) fail(`${tag}: done ${done}`);
  await page.getByTestId("ln-back").click();
  // my cards: save anything, then the same again is refused; search a tag
  await page.getByTestId("ln-tab-cards").click();
  await page.getByTestId("ln-savetext").fill("how do I say tea");
  await page.getByTestId("ln-make").click();
  await page.getByTestId("ln-newcard").waitFor();
  await page.getByTestId("ln-savecard").click();
  await page.waitForFunction(() => /Saved to your cards: çay/.test(document.querySelector('[data-testid="ln-msg"]')?.textContent ?? ""));
  await page.getByTestId("ln-savetext").fill("tea again");
  await page.getByTestId("ln-make").click();
  await page.getByTestId("ln-savecard").click();
  if (!/already/.test(await page.getByTestId("ln-problems").innerText())) fail(`${tag}: duplicate not refused`);
  await page.getByTestId("ln-search").fill("site");
  await page.waitForTimeout(200);
  if ((await page.locator('[data-testid^="ln-card-"]').count()) !== 2) fail(`${tag}: search site`);
  await page.getByTestId("ln-search").fill("");
  await page.waitForTimeout(200);
  if (await sideways(page)) fail(`${tag}: cards scroll sideways`);
  await page.screenshot({ path: `${out}/learn_cards_${tag}.png` });
  // practice
  await page.getByTestId("ln-tab-practice").click();
  await page.getByTestId("ln-flash").click();
  const rates = clean(await page.locator(".ln-rates").innerText());
  if (!rates.includes("Again 1 min") || !rates.includes("Hard 5½ min") || !rates.includes("Good 10 min") || !rates.includes("Easy 8 days")) fail(`${tag}: buttons ${rates}`);
  await page.getByTestId("ln-practice").screenshot({ path: `${out}/learn_practice_${tag}.png` });
  await page.getByTestId("ln-rate-good").click();
  if (await sideways(page)) fail(`${tag}: practice scrolls sideways`);
  await page.close();
}
await browser.close();
if (problems) { console.error(problems + " problem(s)"); process.exit(1); }
console.log("Learn screenshots OK");
})();
