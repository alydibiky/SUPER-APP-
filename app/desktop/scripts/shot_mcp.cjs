// MC1 (Ali's OK 2026-12-11): Settings → Outside tools: add Notion (key box, safe-store line), see every action sorted
// "Reads (free) · 2 / Asks you first · 5", nothing runs before the OK, OK reading only, then reading + changes; Remove
// asks; in the chat a change shows "Notion wants to: API-post-page" with exactly what will be sent and Allow once.
// English, light + dark, 1280 and 390. Usage: npm run dev, then SHOT_URL=… SHOT_DIR=… NODE_PATH=$(npm root -g) node scripts/shot_mcp.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 2 : 1, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_theme", s); localStorage.setItem("sa_lang", "en"); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("feat-settings").click();
  await page.setViewportSize({ width, height: 900 });
  const sec = page.getByTestId("set-mcp");
  await sec.scrollIntoViewIfNeeded();
  await page.getByTestId("mcp-add-notion").click();
  if ((await page.getByTestId("mcp-line").inputValue()) !== "npx -y @notionhq/notion-mcp-server@2.6.1") fail(`${tag}: preset command`);
  await page.getByTestId("mcp-line").fill("npx -y @notionhq/notion-mcp-server@2.6.1 --token ntn_123");
  await page.getByTestId("mcp-key").fill("ntn_abc");
  await page.getByTestId("mcp-add").click();
  if (!(await page.getByTestId("mcp-err").innerText()).includes("looks like a key")) fail(`${tag}: key in the command not caught`);
  await page.getByTestId("mcp-line").fill("npx -y @notionhq/notion-mcp-server@2.6.1");
  await sec.screenshot({ path: `${out}/mcp_add_${tag}.png` });
  await page.getByTestId("mcp-add").click();
  const tool = page.getByTestId("mcp-tool-notion");
  await tool.waitFor();
  if ((await tool.getByTestId("mcp-state").innerText()) !== "Waiting for your OK") fail(`${tag}: state before OK`);
  if (!(await tool.getByTestId("mcp-free").innerText()).startsWith("Reads (free) · 2")) fail(`${tag}: free count`);
  if (!(await tool.getByTestId("mcp-asks").innerText()).startsWith("Asks you first · 5")) fail(`${tag}: asks count`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await tool.screenshot({ path: `${out}/mcp_ok_${tag}.png` });
  await tool.getByTestId("mcp-ok-read").click();
  await page.waitForFunction(() => document.querySelector('[data-testid="mcp-tool-notion"] [data-testid="mcp-state"]')?.textContent === "Reading only");
  await tool.getByTestId("mcp-ok-changes").click();
  await page.waitForFunction(() => document.querySelector('[data-testid="mcp-tool-notion"] [data-testid="mcp-state"]')?.textContent === "Reading + changes (each asks)");
  await tool.getByTestId("mcp-remove").click();
  if (!(await tool.innerText()).includes("Remove Notion and its key?")) fail(`${tag}: remove not asked`);
  await page.close();
  // the chat: reading ran, a change asks once
  const p2 = await browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: width === 390 ? 2 : 1, colorScheme: scheme });
  p2.on("pageerror", (e) => fail("page error: " + e.message));
  await p2.addInitScript((s) => { try { localStorage.setItem("sa_theme", s); localStorage.setItem("sa_lang", "en"); } catch {} }, scheme);
  await p2.goto(base);
  await p2.getByTestId("type-box").fill("Add tomorrow's Ahmadi visit to my site visits in Notion");
  await p2.getByTestId("type-box").press("Enter");
  await p2.getByTestId("mcp-ask").waitFor({ timeout: 10000 });
  const a = await p2.getByTestId("mcp-ask").innerText();
  if (!a.includes("Notion wants to: API-post-page") || !a.includes("Ahmadi GC-15 · 12 Dec") || !a.includes("sends, posts or makes something there. It runs once, exactly as shown, only if you tap Allow.")) fail(`${tag}: ask card ${a}`);
  await p2.getByTestId("mcp-ask").scrollIntoViewIfNeeded();
  await p2.locator(".turn").last().screenshot({ path: `${out}/mcp_chat_${tag}.png` });
  await p2.getByTestId("mcp-ask-yes").click();
  await p2.waitForFunction(() => document.body.innerText.includes("to your Site visits in Notion"), null, { timeout: 15000 });
  await p2.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "MCP screenshots OK");
process.exit(problems ? 1 : 0);
})();
