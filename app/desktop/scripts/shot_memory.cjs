// Memory (M-U1–U5, Ali's word 2026-12-05; mock-ups M4 + M1): the chat example "Al-Sayer always pays after
// 30 days. Our LTM 1100 day rate there is 1,200 KWD." → small fact saved by itself + price asks first;
// "Forget everything about Al-Sayer" → the list + ask; the Memory screen: groups, search, add, edit,
// a password refused, delete → Undo, trash. English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_memory.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "");
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}${width === 390 ? "_390" : ""}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.goto(base);
  // chat: M-U1 + M-U2
  await page.getByTestId("type-box").fill("Al-Sayer always pays after 30 days. Our LTM 1100 day rate there is 1,200 KWD.");
  await page.getByTestId("type-box").press("Enter");
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("mem-ask-price").waitFor({ timeout: 10000 });
  const t1 = clean(await page.locator(".turn").last().innerText());
  if (!t1.includes("Remembered") || !t1.includes("Al-Sayer Group pays after 30 days")) fail(`${tag}: small fact line: ${t1}`);
  if (!t1.includes("A price: remember it?") || !t1.includes("LTM 1100 · Kuwait · day rate 1,200 KWD")) fail(`${tag}: price ask: ${t1}`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/memory_price_${tag}.png` });
  await page.getByTestId("mem-ask-yes").click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  // chat: M-U4
  await page.getByTestId("chat-input").fill("Forget everything about Al-Sayer");
  await page.getByTestId("chat-input").press("Enter");
  await page.getByTestId("mem-ask-forget").waitFor({ timeout: 10000 });
  const f = clean(await page.getByTestId("mem-ask-forget").innerText());
  if (!f.includes("Forget these 2 facts about Al-Sayer?") || !f.includes("Forget them") || !f.includes("Keep")) fail(`${tag}: forget ask: ${f}`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/memory_forget_${tag}.png` });
  await page.getByTestId("mem-ask-yes").click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const t2 = clean(await page.locator(".turn").last().innerText());
  if (!t2.includes("Forgot 2 facts (in the Memory trash).") || !t2.includes("Undo")) fail(`${tag}: forgot line: ${t2}`);
  if (width === 390) await page.screenshot({ path: `${out}/memory_chat_phone_${scheme}.png` });
  // the Memory screen (M-U3)
  if (width === 390) await page.setViewportSize({ width: 1280, height: 900 });
  await page.getByRole("button", { name: "All", exact: true }).click().catch(() => {});
  await page.getByTestId("feat-memory").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("memory").waitFor();
  const groups = await page.locator(".memgroup h2").allInnerTexts();
  if (groups.join(",").toLowerCase() !== "prices,clients,companies,preferences") fail(`${tag}: groups ${groups}`);
  if (clean(await page.getByTestId("mem-count").innerText()) !== "4 things remembered · stored only on this laptop") fail(`${tag}: count ${await page.getByTestId("mem-count").innerText()}`);
  if (width === 1280) await page.getByTestId("memory").screenshot({ path: `${out}/memory_screen_${tag}.png` });
  // search
  await page.getByTestId("mem-search").fill("kwd");
  if ((await page.locator(".memrow").count()) !== 1) fail(`${tag}: search kwd`);
  await page.getByTestId("mem-search").fill("");
  // add: a password is refused, a fact is kept
  await page.getByTestId("mem-add").click();
  await page.getByTestId("mem-text").fill("Office wifi password is crane2026");
  await page.getByTestId("mem-save").click();
  if (!(await page.getByTestId("mem-err").innerText()).includes("never kept")) fail(`${tag}: password not refused`);
  await page.getByTestId("mem-group").selectOption("people");
  await page.getByTestId("mem-text").fill("Hassan: site manager in Jahra");
  await page.getByTestId("mem-save").click();
  await page.getByTestId("mem-g-people").waitFor();
  // edit
  await page.locator("[data-testid^=mem-edit-]").first().click();
  if (width === 1280) await page.getByTestId("memory").screenshot({ path: `${out}/memory_edit_${tag}.png` });
  await page.getByTestId("mem-text").fill("Day rate LTM 1100 in Kuwait: 1,250 KWD");
  await page.getByTestId("mem-save").click();
  if (!(await page.getByTestId("mem-g-prices").innerText()).includes("1,250 KWD")) fail(`${tag}: edit`);
  // delete → Undo; trash
  const before = await page.locator(".memrow").count();
  await page.locator("[data-testid^=mem-del-]").last().click();
  await page.getByTestId("mem-undo").waitFor();
  if ((await page.locator(".memlist .memrow").count()) !== before - 1) fail(`${tag}: delete`);
  await page.getByTestId("mem-trash-toggle").click();
  if (width === 1280) await page.getByTestId("memory").screenshot({ path: `${out}/memory_trash_${tag}.png` });
  await page.getByTestId("mem-undo-btn").click();
  if ((await page.locator(".memlist .memrow").count()) !== before) fail(`${tag}: undo`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`);
  if (width === 390) await page.screenshot({ path: `${out}/memory_phone_${scheme}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "Memory screenshots OK");
process.exit(problems ? 1 : 0);
})();
