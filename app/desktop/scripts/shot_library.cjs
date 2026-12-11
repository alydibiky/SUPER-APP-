// LIB (Ali's OK 2026-12-07, LIB-U1–U12): the 📚 Using line and the 📖 chips (gold = checked, coral = not found), the
// real page beside the answer with the sentence in gold, "Everything each book says", the 📚 Libraries screen
// (list, ask box, books, Remove… asks first, + New library) and "Add 3 books to Crane manuals?". Preview stand-ins
// only. English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_library.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`); };
const Q = "What must I check before setting the outriggers?";
async function start(width, scheme) {
  const page = await browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  return page;
}
async function ask(page, text) {
  await page.getByTestId("chat-input").fill(text);
  await page.getByTestId("chat-input").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
}
async function openLibraries(page, width) {
  if (width === 390) await page.setViewportSize({ width: 1280, height: 900 });
  await page.getByRole("button", { name: "All", exact: true }).click().catch(() => {});
  await page.getByTestId("feat-libraries").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("libraries").waitFor();
}

for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  let page = await start(width, scheme);
  // LIB-U1/U2/U4/U5: the answer in the chat
  await page.getByTestId("type-box").fill(Q);
  await page.getByTestId("type-box").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const turn = page.locator(".turn").last();
  const using = clean(await turn.getByTestId("lib-using").innerText());
  if (!using.startsWith("📚 Using Crane manuals")) fail(`${tag}: using line: ${using}`);
  const chips = turn.getByTestId("cite-chip");
  if ((await chips.count()) !== 4) fail(`${tag}: ${await chips.count()} chips`);
  if (clean(await chips.first().innerText()) !== "📖 Mobile Crane Operating Manual · p. 42") fail(`${tag}: chip: ${await chips.first().innerText()}`);
  if ((await turn.locator(".citechip.bad").count()) < 1) fail(`${tag}: no coral chip`);
  const nf = clean(await turn.getByTestId("lib-not-found").innerText());
  if (!nf.includes("Not found on its page") || !nf.includes("p. 118") || !nf.includes("The AI tried 3 times")) fail(`${tag}: not found: ${nf}`);
  const chk = clean(await turn.getByTestId("lib-check").innerText());
  if (chk !== "Code checked 4 citations · 3 ✓ · 1 not found (shown, never hidden)") fail(`${tag}: check line: ${chk}`);
  const meta = clean(await turn.getByTestId("lib-meta").innerText());
  if (meta !== "From 📚 Crane manuals · 2 books cited · nothing sent") fail(`${tag}: meta: ${meta}`);
  await sideways(page, tag + " answer");
  await turn.screenshot({ path: `${out}/library_answer_${tag}.png` });
  // LIB-U3: tap a chip → the page beside the answer, its sentence marked in gold; › goes to the next citation
  await chips.first().click();
  await page.getByTestId("page-viewer").waitFor();
  const marked = clean(await page.getByTestId("page-viewer").locator("mark").first().innerText());
  if (!marked.startsWith("The ground under each outrigger pad must be firm and level")) fail(`${tag}: marked: ${marked}`);
  if (clean(await page.getByTestId("page-label").innerText()) !== "p. 42 of 236") fail(`${tag}: page label: ${await page.getByTestId("page-label").innerText()}`);
  await sideways(page, tag + " page");
  await page.screenshot({ path: `${out}/library_page_${tag}.png` });
  await page.getByTestId("page-next").click();
  await page.waitForFunction(() => (document.querySelector("[data-testid=page-viewer] mark")?.textContent ?? "").includes("1 m"));
  await page.getByTestId("page-next").click();
  await page.waitForFunction(() => (document.querySelector("[data-testid=page-viewer] b")?.textContent ?? "").includes("Site Safety"));
  await page.getByTestId("page-close").click();
  // LIB-U6: Everything each book says
  await page.locator(".turn").last().getByTestId("lib-everything").click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const each = clean(await page.locator(".turn").last().getByTestId("lib-each").innerText());
  if (each !== "Each book, then combined · 18 books read · 3 had something") fail(`${tag}: each: ${each}`);
  if (clean(await page.locator(".turn").last().getByTestId("lib-nothing").innerText()) !== "15 other books: nothing about this") fail(`${tag}: nothing line`);
  await page.locator(".turn").last().screenshot({ path: `${out}/library_everything_${tag}.png` });
  // LIB-U1: the 📚 button: pick a library, or let the AI pick
  await page.getByTestId("lib-btn").click();
  await page.getByTestId("lib-picker").waitFor();
  if ((await page.getByTestId("lib-pick").count()) !== 5) fail(`${tag}: picker shows ${await page.getByTestId("lib-pick").count()} libraries`);
  await page.locator(".composer").screenshot({ path: `${out}/library_picker_${tag}.png` }).catch(() => page.screenshot({ path: `${out}/library_picker_${tag}.png` }));
  await page.getByTestId("lib-pick").nth(2).click();
  if (!clean(await page.getByTestId("lib-chosen").innerText()).includes("Crane manuals")) fail(`${tag}: chosen chip`);
  // LIB-U11: files in the box + "add these to my crane manuals" → asked first
  await page.evaluate(() => window.__previewDrop("invoices"));
  await page.getByTestId("chat-input").fill("add these to my crane manuals");
  await page.getByTestId("chat-input").press("Enter");
  await page.getByTestId("lib-add-ask").waitFor();
  const addq = clean(await page.getByTestId("lib-add-ask").innerText());
  if (!addq.includes("to 📚 Crane manuals?") || !addq.includes("Another library") || !addq.includes("Cancel")) fail(`${tag}: add ask: ${addq}`);
  await page.getByTestId("lib-add-ask").screenshot({ path: `${out}/library_addask_${tag}.png` });
  await page.getByTestId("lib-add-cancel").click();
  // LIB-U7–U10: the Libraries screen
  await openLibraries(page, width);
  const items = await page.getByTestId("lib-item").allInnerTexts();
  if (items.length !== 5) fail(`${tag}: ${items.length} libraries`);
  await page.getByTestId("lib-item").nth(2).click();
  // 4 books since the OCR pack (Lesson 76): picture pages are read now, and a scanned manual was added to the sample
  if ((await page.getByTestId("lib-book").count()) !== 4) fail(`${tag}: ${await page.getByTestId("lib-book").count()} books`);
  const b2 = clean(await page.getByTestId("lib-book").nth(1).innerText());
  if (!b2.includes("Rigging and Lifting Handbook") || !b2.includes("310 pages") || b2.includes("are pictures")) fail(`${tag}: book row: ${b2}`);
  const scan = clean((await page.getByTestId("lib-book").allInnerTexts()).find((t) => t.includes("LTM 1100 service manual")) ?? "");
  if (!scan.includes("46 pages") || !scan.includes("46 scanned pictures") || !scan.includes("Not searchable yet")) fail(`${tag}: scan row: ${scan}`);
  await page.getByTestId("lib-remove").nth(1).click();
  const rm = clean(await page.getByTestId("lib-remove-ask").innerText());
  if (!rm.includes("Rigging and Lifting Handbook") || !rm.includes("Crane manuals")) fail(`${tag}: remove ask: ${rm}`);
  await sideways(page, tag + " libraries");
  await page.screenshot({ path: `${out}/library_screen_${tag}.png`, fullPage: width === 390 });
  await page.getByTestId("lib-remove-cancel").click();
  // the ask box: an answer that looks like the chat's
  await page.getByTestId("lib-ask").fill(Q);
  await page.getByTestId("lib-ask-btn").click();
  await page.locator(".libscreen [data-testid=lib-meta]").waitFor({ timeout: 15000 });
  if ((await page.locator(".libscreen [data-testid=cite-chip]").count()) !== 4) fail(`${tag}: ask box chips`);
  await page.locator(".libscreen [data-testid=cite-chip]").first().click();
  await page.locator(".libscreen [data-testid=page-viewer] mark").waitFor();
  await page.screenshot({ path: `${out}/library_ask_${tag}.png`, fullPage: width === 390 });
  // + New library: a name already used is refused in words
  await page.getByTestId("lib-new").click();
  await page.getByTestId("lib-new-name").fill("crane MANUALS");
  await page.getByTestId("lib-new-create").click();
  const err = clean(await page.getByTestId("lib-new-error").innerText());
  if (!/already/i.test(err)) fail(`${tag}: name error: ${err}`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "library shots: all checks passed");
process.exit(problems ? 1 : 0);
})();
