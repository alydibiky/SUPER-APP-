// Assistants (DS2 / DS2a–c, Ali's OK 2026-12-06): the Assistants screen with the brand kit; in the chat,
// Ali's own sentence → "Save this as an assistant?" → Save; the quote message → "Using: Crane quotes ·
// Gulf clients"; "a PowerPoint quote" → "Two assistants fit. Which one?". English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_assistants.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "");
const say = async (page, text) => {
  const box = (await page.getByTestId("chat-input").isVisible()) ? page.getByTestId("chat-input") : page.getByTestId("type-box");
  await box.fill(text);
  await box.press("Enter");
};
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}${width === 390 ? "_390" : ""}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.goto(base);
  // 1. the Assistants screen
  await page.getByRole("button", { name: "Assistants" }).first().click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("assistants").waitFor();
  const cards = page.getByTestId("asst-card-row");
  if ((await cards.count()) !== 2) fail(`${tag}: ${await cards.count()} assistants`);
  const first = clean(await cards.first().innerText());
  for (const w of ["Crane quotes · Gulf clients", "Used in 4 chats", "Nile gold + your brand kit", "Formal Arabic, KWD with 3 decimals", "quote, عرض سعر, Kuwait, Al-Sayer", "A&A"]) if (!first.includes(w)) fail(`${tag}: card misses ${w}: ${first}`);
  if (!(await page.getByTestId("brand-kit").isVisible())) fail(`${tag}: brand kit`);
  // delete asks first, Undo puts it back
  await cards.nth(1).getByTestId("asst-delete").click();
  if (!(await page.getByTestId("asst-delete-ask").isVisible())) fail(`${tag}: delete didn't ask`);
  await page.getByTestId("asst-delete-yes").click();
  if ((await cards.count()) !== 1) fail(`${tag}: not deleted`);
  await page.getByTestId("asst-undo").click();
  if ((await cards.count()) !== 2) fail(`${tag}: undo`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: screen scrolls sideways`);
  await page.screenshot({ path: `${out}/assistants_${tag}.png`, fullPage: width === 390 });
  // the chat example makes "Crane quotes · Gulf clients" again, so the example one goes first
  await cards.first().getByTestId("asst-delete").click();
  await page.getByTestId("asst-delete-yes").click();
  // 2. say it in chat → Save card → Save
  await say(page, "لما أعمل عروض أسعار لعملاء الخليج، استخدم ثيم النيل الذهبي ورد بالعربي الفصحى والدينار بثلاث خانات");
  const card = page.getByTestId("asst-card");
  await card.waitFor();
  const rows = clean(await card.innerText());
  for (const w of ["Save this as an assistant?", "Crane quotes · Gulf clients", "Nile gold + your brand kit", "quote, عرض سعر, Gulf clients, عملاء الخليج"]) if (!rows.includes(w)) fail(`${tag}: save card misses ${w}: ${rows}`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/assistant_card_${tag}.png` });
  await card.getByTestId("card-save").click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const saved = clean(await page.locator(".turn").last().innerText());
  if (!saved.includes("Saved the assistant “Crane quotes · Gulf clients”")) fail(`${tag}: saved line: ${saved}`);
  // 3. the quote message → Using chip (one assistant fits)
  await say(page, "اعمل عرض سعر لمجموعة الساير: LTM 1100 خمس أيام بـ 1,200 دينار + نقل 350");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const chip = clean(await page.getByTestId("using").last().innerText());
  if (!chip.startsWith("Using: Crane quotes · Gulf clients")) fail(`${tag}: chip: ${chip}`);
  // 4. two fit → asked
  await say(page, "Make a PowerPoint quote");
  await page.getByTestId("asst-which").waitFor();
  const which = clean(await page.getByTestId("asst-which").innerText());
  if (!which.includes("Two assistants fit. Which one?")) fail(`${tag}: which: ${which}`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/assistant_which_${tag}.png` });
  await page.getByTestId("asst-which-a2").click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const chip2 = clean(await page.getByTestId("using").last().innerText());
  if (!chip2.startsWith("Using: Fleet decks")) fail(`${tag}: chip after pick: ${chip2}`);
  await page.getByTestId("using-change").last().click();
  await page.getByTestId("using-menu").waitFor();
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: chat scrolls sideways`);
  if (width === 1280) await page.locator(".turn").last().screenshot({ path: `${out}/assistant_using_${tag}.png` });
  else await page.screenshot({ path: `${out}/assistant_chat_phone_${scheme}.png` });
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "assistants screenshots OK");
process.exit(problems ? 1 : 0);
})();
