// U10–U11 (Ali's OK 2026-12-03, docs/MAIN_SCREEN.md): orders from the type box and the Organizer chat pinned at
// the top of Chat (rename, move into a project, delete asks first, which one?, what's waiting), and a project
// page listing its chats. Preview stand-ins only. English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_organizer.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`); };
const box = async (page, text) => { await page.getByTestId("type-box").fill(text); await page.getByTestId("type-box").press("Enter"); };
const toAll = (page) => page.getByRole("button", { name: "All", exact: true }).click();
async function newChat(page, text) {
  await page.getByTestId("chat-new").click();
  await page.getByTestId("chat-input").fill(text);
  await page.getByTestId("chat-input").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
}
const lines = async (page) => (await page.getByTestId("org-line").allInnerTexts()).map((l) => clean(l).replace(/^[✓•?!] /, ""));

for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); localStorage.removeItem("sa_organizer"); } catch {} });
  await page.goto(base);
  // three saved chats (the preview keeps them like the app does)
  await box(page, "Crane 25t load chart for the 6 October site");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  await newChat(page, "Turkish practice");
  await newChat(page, "Turkish grammar");
  // an order from the type box on another screen: carried out, written in the Organizer
  await toAll(page);
  await box(page, "move chat crane to the Adrighem project");
  await page.getByTestId("organizer").waitFor();
  await page.getByTestId("org-box").fill("rename chat crane to Load chart · 6 October");
  await page.getByTestId("org-box").press("Enter");
  await page.getByTestId("org-box").fill("افتح الشات turkish");
  await page.getByTestId("org-box").press("Enter");
  await page.getByTestId("org-box").fill("what's waiting?");
  await page.getByTestId("org-box").press("Enter");
  await page.getByTestId("org-box").fill("delete chat Turkish grammar");
  await page.getByTestId("org-box").press("Enter");
  await page.getByTestId("org-box").fill("how do I calculate the outrigger load?");
  await page.getByTestId("org-box").press("Enter");
  await page.getByTestId("org-yes").waitFor();
  const got = await lines(page);
  const want = [
    'Moved "Crane 25t load chart for the 6 October site" → Adrighem. Open',
    'Renamed "Crane 25t load chart for the 6 October site" → "Load chart · 6 October". Open',
    '2 chats fit "turkish". Which one?',
    "Your latest chats:",
    "Sessions and reminders are added here when they are built.",
    'Move the chat "Turkish grammar" to the trash? A copy is kept in the trash folder. Move to trash Don\'t',
    "That isn't an order I know. Send it to the Chat instead? Send to Chat",
  ];
  for (const w of want) if (!got.some((g) => g.startsWith(w))) fail(`${tag}: missing line ${w}\n  got ${JSON.stringify(got)}`);
  await page.setViewportSize({ width, height: 900 });
  await sideways(page, tag + " organizer");
  await page.screenshot({ path: `${out}/organizer_${tag}.png`, fullPage: false });
  // delete asks first: Don't keeps it
  await page.getByRole("button", { name: "Don't" }).click();
  if (!(await lines(page)).some((l) => l.includes("Kept. Nothing was deleted."))) fail(`${tag}: "Don't" not shown`);
  // the project page lists the moved chat
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.getByRole("button", { name: "Adrighem" }).first().click();
  await page.getByTestId("project-page").waitFor();
  const proj = clean(await page.getByTestId("project-page").innerText());
  if (!proj.includes("Load chart · 6 October") || proj.includes("Turkish")) fail(`${tag}: project page: ${proj}`);
  await page.setViewportSize({ width, height: 900 });
  await sideways(page, tag + " project");
  await page.screenshot({ path: `${out}/project_${tag}.png` });
  // an order typed in the type box jumps there
  await box(page, "افتح الموديلات");
  await page.getByTestId("feat-models").waitFor({ state: "attached" });
  await page.waitForTimeout(300);
  if ((await page.getByTestId("feat-models").getAttribute("aria-current")) !== "true") fail(`${tag}: "افتح الموديلات" didn't open Models`);
  // the command bar: Ctrl K from any screen, type, Enter opens; Esc closes
  await page.keyboard.press("Control+K");
  await page.getByTestId("pal-input").fill("الم");
  const rows = (await page.locator(".pal .row .t").allInnerTexts()).map(clean);
  if (!rows.includes("Study") || !rows.includes("Models")) fail(`${tag}: command bar "الم": ${JSON.stringify(rows)}`);
  await page.getByTestId("pal-input").fill("load");
  await sideways(page, tag + " palette");
  await page.screenshot({ path: `${out}/palette_${tag}.png` });
  await page.getByTestId("pal-input").press("Enter");
  await page.getByTestId("palette").waitFor({ state: "detached" });
  if (!(await page.getByTestId("chat-input").isVisible())) fail(`${tag}: Enter on a chat didn't open it`);
  await page.getByRole("button", { name: "All", exact: true }).click();
  await page.keyboard.press("Control+K");
  await page.getByTestId("pal-input").fill("open settings");
  await page.getByTestId("pal-input").press("Enter");
  await page.waitForTimeout(300);
  if ((await page.getByTestId("feat-settings").getAttribute("aria-current")) !== "true") fail(`${tag}: "open settings" in the command bar didn't open Settings`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "organizer screens: all checks passed");
process.exit(problems ? 1 : 0);
})();
