// VI1: the Video screen on the approved example: a 3:00 site video → a 45 s Reels post (12 + 15 + 18 = 45 s), What I
// understood, Make it (saved), the timeline: moving a part changes the total; a bad part is refused in words; the frame
// can change. Light/dark, 1280/390.
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/\s+/g, " ").trim();
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 2 : 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail(`${tag}: page error: ` + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-video").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("vi-pick").click();
  if (clean(await page.getByTestId("vi-info").innerText()) !== "Sokhna lift.mp4 · 3:00 · 1920×1080") fail(`${tag}: info`);
  await page.getByTestId("vi-say").fill("Make a 45-second post from this 3-minute site video, Arabic subtitles, our logo");
  await page.getByTestId("vi-plan").click();
  await page.getByTestId("vi-plancard").waitFor();
  const pc = clean(await page.getByTestId("vi-plancard").innerText());
  for (const w of ["Plan: 3:00 → 45 s", "0:12 → 0:24 12 s", "0:51 → 1:06 15 s", "1:40 → 1:58 18 s", "Total 45 s", "What I understood", "Silences removed", "Arabic subtitles from the Transcriber", "Your logo top right · 1080×1920 for Reels", "Make it", "Open the timeline"]) if (!pc.includes(w)) fail(`${tag}: plan misses ${w}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("video").screenshot({ path: `${out}/video_plan_${tag}.png` });
  // the timeline: part 3 ends at 1:55 → total 42 s; a part past the end → refused in words
  await page.getByTestId("vi-timeline-btn").click();
  await page.getByTestId("vi-to-2").fill("115");
  await page.getByTestId("vi-to-2").blur();
  await page.waitForFunction(() => document.querySelector('[data-testid="vi-total"]')?.textContent === "42 s");
  await page.getByTestId("vi-platform").selectOption("square");
  if (!(await page.getByTestId("vi-mine").isVisible())) fail(`${tag}: no note that the plan is now Ali's`);
  await page.getByTestId("vi-plancard").screenshot({ path: `${out}/video_timeline_${tag}.png` });
  await page.getByTestId("vi-to-2").fill("200");
  await page.getByTestId("vi-to-2").blur();
  await page.getByTestId("vi-err").waitFor();
  if (!clean(await page.getByTestId("vi-err").innerText()).includes("part 3 is outside the video")) fail(`${tag}: outside not refused`);
  if (clean(await page.getByTestId("vi-total").innerText()) !== "42 s") fail(`${tag}: total changed by a refused edit`);
  await page.getByTestId("vi-make").click();
  await page.getByTestId("vi-saved").waitFor({ timeout: 5000 });
  if (!clean(await page.getByTestId("vi-saved").innerText()).includes("Videos\\Sokhna lift · 42 s · square.mp4")) fail(`${tag}: saved ${await page.getByTestId("vi-saved").innerText()}`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "all checks passed");
process.exit(problems ? 1 : 0);
})();
