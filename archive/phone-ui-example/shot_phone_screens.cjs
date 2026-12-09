// The phone app's first screens (U5–U7, Ali's OK 2026-12-08) in phone mode (?phone), 390 wide, light + dark, on
// a phone set to Cairo time: home (U6), the laptop out of reach with the saved chats and library search (U5), the
// waiting list going waiting → sent → done with one 🔔 notice (U7). And the laptop side: Settings → Phone link →
// "Kept on the phone" (sizes add up, unticking takes a library off) and "Arrived from the phone", 1280 + 390.
// Usage: npm run dev (port 1420), then node scripts/shot_phone_screens.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/\s+/g, " ").trim();
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`); };
for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_390`;
  const open = async (q) => {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, colorScheme: scheme, timezoneId: "Africa/Cairo" });
    page.on("pageerror", (e) => fail("page error: " + e.message));
    await page.addInitScript((s) => { try { localStorage.setItem("sa_theme", s); localStorage.removeItem("sa_phone_queue"); } catch {} }, scheme);
    await page.goto(base + q);
    await page.getByTestId("pm").waitFor();
    return page;
  };
  // U6 + U5: no connection
  let p = await open("?phone&net=off");
  if (clean(await p.getByTestId("pm-net").innerText()) !== "No connection") fail(`${tag}: net chip`);
  const off = clean(await p.getByTestId("pm-offline").innerText());
  if (!off.includes("Laptop not reachable") || !off.includes("(updated 17:20)")) fail(`${tag}: offline banner: ${off}`);
  const tiles = (await p.locator(".pm-tile").allInnerTexts()).map(clean);
  if (tiles.join("|") !== "💬 Chat|🎙 Voice note|📚 Libraries|🕘 Old chats") fail(`${tag}: tiles ${tiles}`);
  const ql = clean(await p.getByTestId("pm-qline").innerText());
  if (ql !== "Waiting to send · 4 items · 3 voice notes 4:05") fail(`${tag}: queue line: ${ql}`);
  await sideways(p, tag);
  await p.screenshot({ path: `${out}/phoneapp_home_offline_${tag}.png` });
  await p.getByTestId("pm-chats").click();
  if ((await p.getByTestId("pm-chatrow").count()) !== 2) fail(`${tag}: saved chats`);
  await p.getByTestId("pm-chatrow").nth(1).click();
  const cv = clean(await p.getByTestId("pm-chatview").innerText());
  if (!cv.includes("14 ÷ 17.5 = 80٪")) fail(`${tag}: chat: ${cv}`);
  await p.screenshot({ path: `${out}/phoneapp_chat_offline_${tag}.png` });
  await p.getByRole("button", { name: "← Old chats" }).click();
  await p.getByTestId("pm-back").click();
  await p.getByTestId("pm-libs").click();
  await p.getByTestId("pm-find").fill("winch brake");
  const hit = clean(await p.getByTestId("pm-hit").first().innerText());
  if (!hit.startsWith("Crane manuals · Rigging handbook · p. 42")) fail(`${tag}: hit: ${hit}`);
  await p.screenshot({ path: `${out}/phoneapp_libs_offline_${tag}.png` });
  await p.getByTestId("pm-back").click();
  await p.getByTestId("pm-qline").click();
  const states = (await p.getByTestId("pm-qstate").allInnerTexts()).join(",");
  if (states !== "waiting,waiting,waiting,waiting") fail(`${tag}: offline states ${states}`);
  await p.waitForTimeout(2500);
  if ((await p.getByTestId("pm-qstate").allInnerTexts()).join(",") !== states) fail(`${tag}: something went out with no connection`);
  await p.screenshot({ path: `${out}/phoneapp_queue_offline_${tag}.png` });
  await p.close();
  // U7: back in reach: waiting → sent → done, one notice
  p = await open("?phone&screen=queue");
  await p.waitForFunction(() => [...document.querySelectorAll("[data-testid=pm-qstate]")].every((e) => e.textContent === "done"), null, { timeout: 8000 }).catch(() => fail(`${tag}: not all done`));
  const bell = clean(await p.getByTestId("pm-bell").innerText());
  if (bell !== "🔔 3 voice notes written · 1 answer ready OK") fail(`${tag}: bell: ${bell}`);
  await sideways(p, tag + " online");
  await p.screenshot({ path: `${out}/phoneapp_queue_done_${tag}.png` });
  await p.getByTestId("pm-back").click();
  await p.getByTestId("pm-chat").click();
  await p.getByTestId("pm-ask-input").fill("Load at 12 m?");
  await p.getByTestId("pm-ask-input").press("Enter");
  if ((await p.getByTestId("pm-qitem").count()) !== 5) fail(`${tag}: question not added`);
  await p.close();
}
// the laptop side: Settings → Phone link
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: scheme, timezoneId: "Africa/Cairo" });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-settings").click();
  await page.getByTestId("set-phone").waitFor();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("phone-turn-on").click();
  await page.getByTestId("phone-keep").waitFor();
  const total = clean(await page.getByTestId("phone-keep-total").innerText());
  if (total !== "On the phone: 96.9 MB") fail(`${tag}: total ${total}`);
  const arr = (await page.getByTestId("phone-arrived").allInnerTexts()).map(clean);
  if (arr.length !== 3 || !arr[0].includes("rigging plan · 2:05 being written") || !arr[2].includes("GC-15 ground check · 1:12 done")) fail(`${tag}: arrived ${arr}`);
  await sideways(page, tag + " settings");
  await page.getByTestId("set-phone").screenshot({ path: `${out}/phone_keep_${tag}.png` });
  await page.getByTestId("phone-keep-lib").nth(1).locator("input").click();
  await page.waitForTimeout(150);
  const t2 = clean(await page.getByTestId("phone-keep-total").innerText());
  if (t2 !== "On the phone: 87.3 MB") fail(`${tag}: after unticking Permits: ${t2}`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problems` : "phone screens: all checks pass");
process.exit(problems ? 1 : 0);
})();
