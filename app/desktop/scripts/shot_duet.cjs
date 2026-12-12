// DU-U1…U9: the assistant that writes first. Laptop: "Needs you" in the side bar with its number, the messages (urgent
// first, where it saw each one, the rule that made it urgent), Do it → the chat opens with the facts, Not now, Stop
// telling me this → a rule; Settings → Assistant (sources with their last check, quiet times, rules with Keep/Remove).
// Phone: the same messages; Do it puts the request in the ask box. Light/dark, laptop 1280 + 390, phone 390.
// Usage: npx vite, then SHOT_URL=… SHOT_DIR=… NODE_PATH=$(npm root -g) node scripts/shot_duet.cjs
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
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_wizard_done", "1"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base);
  const count = await page.getByTestId("needs-count").innerText();
  if (count !== "5") fail(`${tag}: side bar number ${count}`);
  await page.getByTestId("feat-needs").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("needs-you").waitFor();
  const all = clean(await page.getByTestId("needs-you").innerText());
  for (const w of ["Needs you", "Nothing is sent, paid, signed or deleted without your Yes", "Nile Build asked for a price", "Urgent",
    "Because of the rule: Price requests from nile build: urgent", "Delta Steel Co. hasn't paid", "48,450 EGP (42,500 + VAT 5,950) · 9 days late (due 2 Dec)",
    "Insurance ends in 7 days", "Hana (Attune) needs your answer", "Write the reminder", "Make a checklist", "Show the draft", "Ready for you: Gmail · send the reply to Nile Build (nothing is sent until you say Yes)", "Not now", "Stop telling me this"]) {
    if (!all.includes(w)) fail(`${tag}: misses ${w}`);
  }
  // urgent first
  const first = clean(await page.locator(".duet article").first().innerText());
  if (!first.startsWith("Nile Build asked for a price")) fail(`${tag}: urgent not first: ${first}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`);
  await page.getByTestId("needs-you").screenshot({ path: `${out}/duet_needs_${tag}.png` });
  // DA1: the drafted reply is there before pressing; numbers from the mail, the price left to Ali
  await page.getByTestId("du-d1").getByTestId("du-prepared").locator("summary").click();
  const dr = clean(await page.getByTestId("du-d1").getByTestId("du-prepared").innerText());
  if (!dr.includes("To: rfq@nilebuild.example") || !dr.includes("Our price is [Ali: fill in].")) fail(`${tag}: draft ${dr}`);
  await page.getByTestId("du-d1").screenshot({ path: `${out}/duet_draft_${tag}.png` });
  // where I saw it
  await page.getByTestId("du-d2").getByTestId("du-open").click();
  if (clean(await page.getByTestId("du-seen").innerText()) !== "Invoices 2026.xlsx · Dec · G4") fail(`${tag}: open`);
  // Stop telling me this → a rule in plain words
  await page.getByTestId("du-d4").getByTestId("du-stop").click();
  const m = clean(await page.getByTestId("du-msg").innerText());
  if (m !== "Rule added: Don't tell me about support messages from Hana (Attune). You can remove it in Settings → Assistant.") fail(`${tag}: stop ${m}`);
  // Do it → the chat opens with the facts and "show it to me first"
  await page.getByTestId("du-d2").getByTestId("du-do").click();
  await page.getByTestId("chat-screen").waitFor();
  await page.waitForTimeout(400);
  const chat = clean(await page.getByTestId("chat-screen").innerText());
  if (!chat.includes("Delta Steel Co. hasn't paid: Invoice INV-2026-0212") || !chat.includes("Don't send it; show it to me first.")) fail(`${tag}: chat ${chat.slice(0, 300)}`);
  // Settings → Assistant
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.locator(".rail .railbtn").first().click(); // back to the features list
  await page.getByTestId("feat-settings").click();
  await page.setViewportSize({ width, height: 900 });
  const set = page.getByTestId("set-duet");
  await set.scrollIntoViewIfNeeded();
  const st = clean(await set.innerText());
  for (const w of ["Assistant", "Write first when something needs me", "Gmail", "Excel folder", "Attune", "Websites", "Show a Windows notification when a new message arrives (titles only)", "Pause all scheduled tasks", "Last check: Spare-parts supplier portal: changed",
    "Every night 23:00 → 07:00 · Friday 11:30 → 13:30", "Urgent ones still come", "What I learned · 5", "Late invoices only after 7 days",
    "Tell me about website changes from supplier portal once a day · you opened 0 of the last 5", "Don't tell me about support messages from Hana (Attune)"]) {
    if (!st.includes(w)) fail(`${tag}: settings misses ${w}`);
  }
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: settings scrolls sideways`);
  await set.screenshot({ path: `${out}/duet_settings_${tag}.png` });
  // a quiet time typed with Arabic digits
  await page.getByTestId("du-night_to").fill("٠٦:٣٠");
  await page.getByTestId("du-night_to").blur();
  await page.waitForTimeout(200);
  if (!clean(await page.getByTestId("du-quiet-lines").innerText()).includes("Every night 23:00 → 06:30")) fail(`${tag}: quiet time not saved`);
  // Keep a learned rule
  await page.getByTestId("du-keep").first().click();
  if (!clean(await set.innerText()).includes("Kept")) fail(`${tag}: keep`);
  await page.close();
}
// phone
for (const scheme of ["light", "dark"]) {
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_theme", s); localStorage.setItem("sa_pv_duet", "1"); } catch {} }, scheme);
  await page.goto(base + "?phone");
  await page.getByTestId("mb-duet").waitFor();
  const c = clean(await page.getByTestId("mb-duet").innerText());
  for (const w of ["Needs you", "⚠ Nile Build asked for a price", "Delta Steel Co. hasn't paid", "48,450 EGP", "Write the reminder", "Not now", "Stop telling me this"]) if (!c.includes(w)) fail(`phone ${scheme}: misses ${w}`);
  if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`phone ${scheme}: scrolls sideways`);
  await page.getByTestId("mb-duet").screenshot({ path: `${out}/duet_phone_${scheme}_390.png` });
  await page.getByTestId("mb-duet-item").nth(1).getByTestId("mb-duet-do").click();
  await page.waitForTimeout(300);
  const box = await page.locator("textarea.minput").inputValue().catch(() => "");
  if (!box.startsWith("Delta Steel Co. hasn't paid: Invoice INV-2026-0212")) fail(`phone ${scheme}: ask box ${box.slice(0, 120)}`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problem(s)` : "duet shots: all checks passed");
process.exit(problems ? 1 : 0);
})();
