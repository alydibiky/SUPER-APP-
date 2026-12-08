// Q (Ali's OK Q-U1–Q-U5, 2026-12-06): Copy / Ask Claude under answers, the coral "Ask Claude?" line when
// code's check failed, the prompt with client names and prices hidden (one switch shows them), Copy prompt,
// and Claude's answer pasted back: names put back, sums checked by code, Save as a correction.
// Preview stand-ins only; nothing is sent. English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_claude.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/[ \t]+/g, " ").trim();
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)) fail(`${tag}: scrolls sideways`); };
const Q = "For Al-Sayer, LTM 1100 for 5 days at 1,200 KWD and Grove GMK for 3 days at 850.5 KWD, VAT 15 %. Is a 10 % discount on the subtotal better than 2 free days on the LTM 1100?";
const CLAUDE = "Subtotal: 5 × R1 + 3 × R2 = 8,551.50\nDiscount: 10 % of 8,551.50 = 855.15\n2 free days: 2 × R1 = 2,400\nSo the 2 free days save more for Client A.";

for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width, height: 1000 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript(() => { try { localStorage.setItem("sa_lang", "en"); } catch {} });
  await page.context().grantPermissions(["clipboard-read", "clipboard-write"]).catch(() => {});
  await page.goto(base);
  await page.getByTestId("type-box").fill(Q);
  await page.getByTestId("type-box").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const turn = page.locator(".turn").first();
  // Q-U1: code's check failed → the coral line
  const hint = clean(await turn.getByTestId("claude-hint").innerText());
  if (hint !== "Code's check found a problem in this answer. Ask Claude?") fail(`${tag}: hint: ${hint}`);
  // a plain answer has Copy + Ask Claude but no coral line
  await page.getByTestId("chat-input").fill("hi");
  await page.getByTestId("chat-input").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  if (await page.locator(".turn").last().getByTestId("claude-hint").count()) fail(`${tag}: hint on a plain answer`);
  if (!(await page.locator(".turn").last().getByTestId("claude-ask").count())) fail(`${tag}: no Ask Claude on a plain answer`);
  // Q-U3: the prompt, hidden by default
  await turn.getByTestId("claude-hint-btn").click();
  const prompt = clean(await turn.getByTestId("claude-prompt").innerText());
  const want = "My laptop's AI answered, but a code check found a problem in its answer.\n\nQuestion: For Client A, LTM 1100 for 5 days at R1 and Grove GMK for 3 days at R2, VAT 15 %. Is a 10 % discount on the subtotal better than 2 free days on the LTM 1100?";
  if (!prompt.startsWith(want)) fail(`${tag}: prompt start: ${prompt.slice(0, 300)}`);
  for (const bit of ["Al-Sayer", "1,200 KWD", "850.5 KWD", "9,834.23 KWD"]) if (prompt.includes(bit)) fail(`${tag}: prompt leaks ${bit}`);
  if (!prompt.includes("(maths tool: 5*R1 + 3*R2 → R3)\n(maths tool: R3*1.15 → 9834.225)") || !prompt.includes("Code's check: these numbers were not in the tools' results: R5, R6.") || !prompt.endsWith("Please answer step by step, with the numbers.")) fail(`${tag}: prompt body: ${prompt}`);
  const marks = await turn.locator(".claudeprompt mark").allInnerTexts();
  if (marks.slice(0, 3).join(",") !== "Client A,R1,R2") fail(`${tag}: marks ${marks}`);
  await sideways(page, tag + " card");
  await turn.getByTestId("claude-card").scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/claude_card_${tag}.png` });
  // the switch shows them
  await turn.getByTestId("claude-hide").uncheck();
  if (!clean(await turn.getByTestId("claude-prompt").innerText()).includes("For Al-Sayer, LTM 1100 for 5 days at 1,200 KWD")) fail(`${tag}: switch off`);
  await turn.getByTestId("claude-hide").check();
  // Q-U4: Copy prompt (copied, or the text is selected)
  await turn.getByTestId("claude-copy").click();
  await page.waitForTimeout(200);
  const c = clean(await turn.getByTestId("claude-copy").innerText());
  const sel = await turn.getByTestId("claude-select").count();
  if (c !== "✓ Copied" && !sel) fail(`${tag}: copy: ${c}`);
  // Q-U5: paste Claude's answer: names back, sums checked, save as a correction
  await turn.getByTestId("claude-paste").fill(CLAUDE);
  if (clean(await turn.getByTestId("claude-restored").innerText()) !== "Your 4 hidden names and prices were put back.") fail(`${tag}: restored`);
  if (clean(await turn.getByTestId("claude-sums").innerText()) !== "✓ 3 sums checked by code") fail(`${tag}: sums: ${await turn.getByTestId("claude-sums").innerText()}`);
  if (width === 1280 || scheme === "light") { await turn.getByTestId("claude-paste").scrollIntoViewIfNeeded(); await page.screenshot({ path: `${out}/claude_paste_${tag}.png` }); }
  // a wrong sum is caught
  await turn.getByTestId("claude-paste").fill(CLAUDE.replace("= 2,400", "= 2,600"));
  if (clean(await turn.getByTestId("claude-sums").innerText()) !== "✗ 2 × 1,200 KWD = 2,600 is wrong: code gets 2400.") fail(`${tag}: wrong sum: ${await turn.getByTestId("claude-sums").innerText()}`);
  await turn.getByTestId("claude-paste").fill(CLAUDE);
  await turn.getByTestId("claude-save").click();
  await turn.getByTestId("claude-saved").waitFor();
  // the correction keeps Ali's real names and prices
  await page.evaluate(() => 0);
  if (width === 390) await page.setViewportSize({ width: 1280, height: 900 });
  await page.getByRole("button", { name: "All", exact: true }).click().catch(() => {});
  await page.getByTestId("feat-corrections").click();
  const row = clean(await page.locator(".corrrow").first().innerText());
  if (!row.includes("2 free days: 2 × 1,200 KWD = 2,400") || !row.includes("save more for Al-Sayer") || row.includes("R1")) fail(`${tag}: saved correction: ${row}`);
  await page.close();
}
await browser.close();
if (problems) { console.error(`${problems} problem(s)`); process.exit(1); }
console.log("Ask Claude screenshots OK");
})();
