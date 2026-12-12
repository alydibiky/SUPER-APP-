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
  // drag: part 2's right grip pulled left → it ends earlier; the total follows and still adds up
  const before = clean(await page.getByTestId("vi-total").innerText());
  const grip = await page.getByTestId("vi-grip-to-1").boundingBox();
  const track = await page.getByTestId("vi-track").boundingBox();
  const sec = track.width / 180; // 3:00 video
  await page.mouse.move(grip.x + grip.width / 2, grip.y + grip.height / 2);
  await page.mouse.down();
  await page.mouse.move(grip.x + grip.width / 2 - 5 * sec, grip.y + grip.height / 2, { steps: 6 });
  if (!(await page.getByTestId("vi-drag-now").isVisible())) fail(`${tag}: no live line while dragging`);
  await page.mouse.up();
  await page.waitForFunction((b) => document.querySelector('[data-testid="vi-total"]')?.textContent !== b, before);
  const parts = await page.$$eval('[data-testid="vi-parts"] tbody tr', (rs) => rs.map((r) => r.textContent));
  const secs = parts.slice(0, -1).map((t) => parseFloat(t.split(/\d:\d\d(?:\.\d)?/).pop()));
  const total = parseFloat(await page.getByTestId("vi-total").innerText());
  if (Math.abs(secs.reduce((a, b) => a + b, 0) - total) > 0.11) fail(`${tag}: parts ${secs} don't add up to ${total}`);
  if (!(total < 42 && total > 35)) fail(`${tag}: drag did not shorten part 2 (${total})`);
  await page.getByTestId("vi-plancard").screenshot({ path: `${out}/video_drag_${tag}.png` });
  // music: none → choose → its name, then Make it says so
  if (!clean(await page.getByTestId("vi-music").innerText()).includes("Music: none")) fail(`${tag}: music row`);
  await page.getByTestId("vi-music-pick").click();
  if (clean(await page.getByTestId("vi-music-name").innerText()) !== "calm.mp3") fail(`${tag}: music name`);
  const kept = clean(await page.getByTestId("vi-total").innerText());
  await page.getByTestId("vi-to-2").fill("200");
  await page.getByTestId("vi-to-2").blur();
  await page.getByTestId("vi-err").waitFor();
  if (!clean(await page.getByTestId("vi-err").innerText()).includes("part 3 is outside the video")) fail(`${tag}: outside not refused`);
  if (clean(await page.getByTestId("vi-total").innerText()) !== kept) fail(`${tag}: total changed by a refused edit`);
  await page.getByTestId("vi-make").click();
  await page.getByTestId("vi-saved").waitFor({ timeout: 5000 });
  const sv = clean(await page.getByTestId("vi-saved").innerText());
  if (!/Videos\\Sokhna lift · \d+ s · square\.mp4 · music: calm\.mp3 Show in folder/.test(sv)) fail(`${tag}: saved ${sv}`);
  await page.getByTestId("vi-saved").screenshot({ path: `${out}/video_saved_${tag}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "all checks passed");
process.exit(problems ? 1 : 0);
})();
