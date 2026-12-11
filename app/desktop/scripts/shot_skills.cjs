// Skills screens (SK-U3, SK-U5, SK-U6; Ali's picks 2026-12-09: SL3 · SP2 · SA4 · SC3): grouped cards with
// switches; a skill's page (About · Used in · File); + Add skill → From a file → the check card → added;
// the same again → "Replace"; a broken file refused in words; Remove asks first; Make one from a chat → the
// skill creator and the same check card; a quote → steps folded into "✓ N steps", the skill chip and
// "Not this skill" → answered again without it. English only (new screens), light + dark, 1280 and 390 px.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_skills.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const MD = "---\nname: invoice-ar\ndescription: Arabic invoice for crane work. فاتورة.\n---\n1. Ask for the client.\n";
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const shot = (loc, name) => loc.screenshot({ path: `${out}/skills_${name}_${tag}.png` });
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 2 : 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.goto(base);
  await page.getByTestId("feat-skills").click();
  await page.getByTestId("skills").waitFor();
  await page.setViewportSize({ width, height: 900 });
  const sideways = async (where) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: ${where} scrolls sideways`); };
  // SL3: the groups and the count
  const all = await page.getByTestId("skills").innerText();
  for (const w of ["Skills · 8", "WORK", "PAPERS", "LEARNING", "crane-quotation", "turkish-practice"]) if (!all.toUpperCase().includes(w.toUpperCase())) fail(`${tag}: list misses ${w}`);
  await shot(page.getByTestId("skills"), "list");
  await sideways("list");
  // Skill library: comes switched off and says which collection it is from
  if ((await page.getByTestId("skill-on-frontend-design").getAttribute("aria-checked")) !== "false") fail(`${tag}: library skill is not off`);
  await page.getByTestId("skill-open-frontend-design").click();
  const lib = await page.getByTestId("skill-page-frontend-design").innerText();
  if (!lib.includes("From the skill library: anthropic (switch on to use)")) fail(`${tag}: library source missing: ${lib}`);
  await shot(page.getByTestId("skill-page-frontend-design"), "library");
  await page.getByTestId("skill-back").click();
  // switch off and on
  await page.getByTestId("skill-on-rfq-reply").click();
  if ((await page.getByTestId("skill-on-rfq-reply").getAttribute("aria-checked")) !== "false") fail(`${tag}: switch didn't turn off`);
  await page.getByTestId("skill-on-rfq-reply").click();
  // SA4: the menu
  await page.getByTestId("skill-add").click();
  await page.getByTestId("skill-add-menu").waitFor();
  await shot(page.getByTestId("skills"), "addmenu");
  await page.getByTestId("skill-add-drop").click();
  await page.getByTestId("skill-drop").waitFor();
  // From a file → the check card → Add
  const file = { name: "SKILL.md", mimeType: "text/markdown", buffer: Buffer.from(MD) };
  await page.getByTestId("skill-file").setInputFiles(file);
  await page.getByTestId("skill-check").waitFor();
  const card = await page.getByTestId("skill-check").innerText();
  for (const w of ["invoice-ar", "characters (max 1,024)", "(max 256 KB)", "Programs inside", "None", "Works in Claude"]) if (!card.includes(w)) fail(`${tag}: check card misses ${w}: ${card}`);
  await page.getByTestId("skill-check-show").click();
  await shot(page.getByTestId("skill-check"), "check");
  await page.getByTestId("skill-check-add").click();
  await page.getByTestId("skills-ok").waitFor();
  await page.getByTestId("skill-invoice-ar").waitFor();
  // the same file again → Replace
  await page.getByTestId("skill-file").setInputFiles(file);
  await page.getByTestId("skill-check-exists").waitFor();
  await page.getByTestId("skill-check-add").click();
  await page.getByTestId("skill-check").waitFor({ state: "detached" });
  // broken → refused in words
  await page.getByTestId("skill-file").setInputFiles({ name: "SKILL.md", mimeType: "text/markdown", buffer: Buffer.from("no header") });
  await page.getByTestId("skills-err").waitFor();
  // SP2: the page, its tabs, Remove asks first
  await page.getByTestId("skill-open-pdf-fill-forms").click();
  await page.getByTestId("skill-page-pdf-fill-forms").waitFor();
  const about = await page.getByTestId("skill-page-pdf-fill-forms").innerText();
  if (!about.includes("fill.py") || !about.includes("after you allow")) fail(`${tag}: about misses the program line: ${about}`);
  await shot(page.getByTestId("skills"), "page");
  await page.getByTestId("skill-back").click();
  await page.getByTestId("skill-open-crane-quotation").click();
  await page.getByTestId("skill-tab-used").click();
  await page.getByTestId("skill-used").waitFor();
  if (!(await page.getByTestId("skill-used").innerText()).includes("Delta Steel")) fail(`${tag}: Used in is empty`);
  await shot(page.getByTestId("skills"), "used");
  await page.getByTestId("skill-tab-file").click();
  await page.getByTestId("skill-body-crane-quotation").waitFor();
  if (!(await page.getByTestId("skill-body-crane-quotation").innerText()).startsWith("---\nname: crane-quotation")) fail(`${tag}: File tab isn't the SKILL.md`);
  await shot(page.getByTestId("skills"), "file");
  await sideways("page");
  await page.getByTestId("skill-back").click();
  await page.getByTestId("skill-open-invoice-ar").click();
  await page.getByTestId("skill-remove-invoice-ar").click();
  await page.getByTestId("skill-remove-ask").waitFor();
  await page.getByTestId("skill-remove-yes").click();
  await page.getByTestId("skill-invoice-ar").waitFor({ state: "detached" });
  // Make one from a chat → the creator, then the same check card
  await page.getByTestId("skill-add").click();
  await page.getByTestId("skill-create").click();
  await page.getByTestId("skill-made").waitFor({ timeout: 15000 });
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  await page.getByTestId("skill-made").getByTestId("skill-check").waitFor();
  await shot(page.locator(".turn").last(), "made");
  await page.getByTestId("skill-check-add").click();
  await page.getByTestId("skill-made-saved").waitFor();
  // SC3: a quote → steps folded when done, the chip, Not this skill
  await page.getByTestId("chat-input").fill("Quote for Delta Steel Co.: 50 t crane, 6 days");
  await page.getByTestId("chat-input").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const box = page.getByTestId("steps-box").last();
  if (!(await box.innerText()).includes("✓ 2 steps")) fail(`${tag}: steps not folded: ${await box.innerText()}`);
  if ((await box.getAttribute("open")) !== null) fail(`${tag}: steps still open when done`);
  await page.getByTestId("skill-chip-crane-quotation").waitFor();
  await shot(page.locator(".turn").last(), "chip");
  await box.locator("summary").click();
  await shot(page.locator(".turn").last(), "steps");
  await page.getByTestId("skill-not-this").last().click();
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const again = await page.locator(".turn").last().innerText();
  if (!again.includes("Answered without the skill") || again.includes("Reading skill")) fail(`${tag}: Not this skill didn't leave it out: ${again}`);
  await page.getByTestId("skill-off-crane-quotation").waitFor();
  await shot(page.locator(".turn").last(), "notthis");
  await sideways("chat");
  // the chip opens the skill's page
  await page.getByTestId("skill-chip-crane-quotation").first().click();
  await page.getByTestId("skill-page-crane-quotation").waitFor();
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "Skills screenshots OK");
process.exit(problems ? 1 : 0);
})();
