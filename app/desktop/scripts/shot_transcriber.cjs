// 🎙 Transcriber (Ali's OK 2026-12-07, TR-U1, U4, U5, U7): the list (Done, Reading… 64 %, waiting), the text with
// times, ▶ per line, the speaker Ali named (Hany), N-E marks (a coral word + a thin-edged line), rename everywhere, Save as Word,
// Remove… asks first, and the speech model's download ask. Preview stand-ins only. English, light + dark, 1280 + 390.
// Usage: npm run dev (port 1420), then NODE_PATH=$(npm root -g) node scripts/shot_transcriber.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const out = process.env.SHOT_DIR ?? "../../docs/img";
const browser = await chromium.launch();
let problems = 0;
const fail = (m) => { problems++; console.error(m); };
const clean = (s) => s.replace(/[⁨⁩]/g, "").replace(/\s+/g, " ").trim();
const sideways = async (page, tag) => { if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth + 1)) fail(`${tag}: scrolls sideways`); };
async function open(width, scheme, q = "") {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_theme", s); } catch {} }, scheme);
  await page.goto(base + q);
  await page.getByRole("button", { name: "All", exact: true }).click().catch(() => {});
  await page.getByTestId("feat-transcriber").click();
  await page.setViewportSize({ width, height: 900 });
  await page.getByTestId("transcriber").waitFor();
  return page;
}
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await open(width, scheme);
  const items = page.getByTestId("tr-item");
  if ((await items.count()) !== 3) fail(`${tag}: ${await items.count()} recordings`);
  const first = clean(await items.nth(0).innerText());
  if (!first.includes("Site call 07-12") || !first.includes("0:27") || !first.includes("2 to check") || !first.includes("Done")) fail(`${tag}: first: ${first}`);
  const second = clean(await items.nth(1).innerText());
  if (!second.includes("Reading… 31 of 48 minutes") || !second.includes("64 %") || !second.includes("48:10")) fail(`${tag}: second: ${second}`);
  const lines = page.getByTestId("tr-line");
  if ((await lines.count()) !== 4) fail(`${tag}: ${await lines.count()} lines`);
  const l0 = clean(await lines.nth(0).innerText());
  if (!l0.startsWith("▶ 0:00 Hany يا باشمهندس الونش الـ 100 طن")) fail(`${tag}: line 1: ${l0}`);
  const l2 = clean(await lines.nth(2).innerText());
  if (!l2.startsWith("▶ 0:13 Speaker 2 تمام")) fail(`${tag}: line 3: ${l2}`);
  // N-E: line 4 has only a thin edge (no fill, no tag); line 3 has one coral word; the key explains both
  if ((await page.locator(".trline.unsure").count()) !== 1 || !(await lines.nth(3).evaluate((e) => e.classList.contains("unsure")))) fail(`${tag}: edged lines`);
  if (clean(await lines.nth(3).innerText()) !== "▶ 0:21 Hany OK, I'll send the photos in 10 minutes") fail(`${tag}: line 4 changed: ${await lines.nth(3).innerText()}`);
  const fill = await lines.nth(3).evaluate((e) => getComputedStyle(e).backgroundColor);
  if (fill !== "rgba(0, 0, 0, 0)") fail(`${tag}: edged line has a fill: ${fill}`);
  const words = page.getByTestId("tr-word");
  if ((await words.count()) !== 1 || (await words.nth(0).innerText()) !== "ومتبدأش") fail(`${tag}: coloured words: ${await words.allInnerTexts()}`);
  if (!clean(await lines.nth(2).innerText()).includes("استخدم الألواح 1.2 × 1.2 متر ومتبدأش الرفع غير لما أشوف الصور")) fail(`${tag}: line 3 text changed`);
  if (clean(await page.getByTestId("tr-key").innerText()) !== "Coral words: the model was not sure of that word (press one to hear its line). A thin coral edge: check the whole line.") fail(`${tag}: key`);
  const head = clean(await page.getByTestId("tr-detail").locator("h2").innerText());
  if (head !== "Site call 07-12 0:27 · 2 speakers · Arabic + English") fail(`${tag}: head: ${head}`);
  await sideways(page, tag);
  await page.getByTestId("transcriber").screenshot({ path: `${out}/transcriber_${tag}.png` });
  await page.getByTestId("tr-lines").screenshot({ path: `${out}/transcriber_marks_${tag}.png` });
  // pressing the coloured word plays its line (U4). This browser has no sound device, so play() is stood in for:
  // it records where the sound was asked to start.
  // The preview has no sound either, so for this one click the app's sound call answers with an empty WAV.
  await page.evaluate(() => {
    HTMLMediaElement.prototype.play = function () { window.__playedAt = this.currentTime; return Promise.resolve(); };
    window.__TAURI_INTERNALS__ = { invoke: async (cmd) => (cmd === "transcriber_sound" ? new ArrayBuffer(44) : null), transformCallback: () => 0 };
  });
  await words.nth(0).click();
  await page.waitForFunction(() => window.__playedAt !== undefined, null, { timeout: 5000 }).catch(() => {});
  const at = await page.evaluate(() => window.__playedAt);
  if (at !== 13.1 || !(await lines.nth(2).evaluate((e) => e.classList.contains("on")))) fail(`${tag}: the coloured word did not play its line (started at ${at})`);
  await lines.nth(2).locator(".trtime").click(); // ■ stops it
  await page.evaluate(() => { delete window.__TAURI_INTERNALS__; });
  // rename Speaker 2 → Eng. Ali everywhere
  await lines.nth(2).locator(".trsp").click();
  await page.getByTestId("tr-rename").locator("input").fill("Eng. Ali");
  await page.getByTestId("tr-rename").locator("input").press("Enter");
  if (!clean(await lines.nth(2).innerText()).startsWith("▶ 0:13 Eng. Ali")) fail(`${tag}: rename: ${await lines.nth(2).innerText()}`);
  // Save as Word
  await page.getByTestId("tr-docx").click();
  const note = clean(await page.getByTestId("tr-note").innerText());
  if (note !== "✓ Saved: Documents\\Super App\\Transcripts\\Site call 07-12.docx") fail(`${tag}: saved: ${note}`);
  // Remove… asks first
  await page.getByTestId("tr-remove").click();
  const ask = clean(await page.getByTestId("tr-remove-ask").innerText());
  if (!ask.includes("Remove “Site call 07-12” from the Transcriber?") || !ask.includes("The original recording file is not touched.")) fail(`${tag}: remove ask: ${ask}`);
  await page.getByTestId("tr-remove-ask").scrollIntoViewIfNeeded();
  await page.getByTestId("tr-detail").screenshot({ path: `${out}/transcriber_save_${tag}.png` });
  await page.close();
  // TR-U1: a recording waiting for the speech model → the download asks first
  const p2 = await open(width, scheme, "?tr=nomodel");
  const m = clean(await p2.getByTestId("tr-model").innerText());
  if (!m.includes("Download the speech model? (one time)") || !m.includes("Qwen3-ASR 1.7B Q8_0 · 2.3 GB · Apache-2.0") || !m.includes("Download 2.3 GB")) fail(`${tag}: model ask: ${m}`);
  if (!clean(await p2.getByTestId("tr-item").nth(2).innerText()).includes("Waiting for the speech model")) fail(`${tag}: needs model line`);
  await sideways(p2, tag + " model");
  await p2.getByTestId("tr-model").screenshot({ path: `${out}/transcriber_model_${tag}.png` });
  await p2.close();
  // TR-U6: the speaker pack asks first (real sizes; the rows add up to the total)
  const p4 = await open(width, scheme, "?tr=nospk");
  const sask = clean(await p4.getByTestId("spk-ask").innerText());
  for (const want of ["Name the speakers? (one-time download)", "Speaker finder (sherpa-onnx) 20 MB Apache-2.0", "Finds where a voice starts and stops 6.0 MB MIT", "Voice fingerprint: tells voices apart 28 MB Apache-2.0", "About 54 MB in all, checked (SHA-256) before use.", "Download 54 MB"])
    if (!sask.includes(want)) fail(`${tag}: speaker ask lacks "${want}": ${sask}`);
  if ((await p4.getByTestId("spk-link").count()) !== 1) fail(`${tag}: no "Name the speakers…" link on a recording without names`);
  await sideways(p4, tag + " speakers");
  await p4.getByTestId("spk-ask").screenshot({ path: `${out}/transcriber_speakers_${tag}.png` });
  await p4.getByTestId("spk-yes").click();
  if (!clean(await p4.getByTestId("spk-ask").innerText()).includes("Getting the speaker pack… 21 MB of 54 MB")) fail(`${tag}: speaker download progress`);
  await p4.close();
  const p5 = await open(width, scheme, "?tr=nospk");
  await p5.getByTestId("spk-no").click();
  if ((await p5.getByTestId("spk-ask").count()) !== 0) fail(`${tag}: Not now didn't close the ask`);
  await p5.getByTestId("spk-link").click();
  if ((await p5.getByTestId("spk-ask").count()) !== 1) fail(`${tag}: the link didn't bring the ask back`);
  await p5.close();
  // TR-U5: the tabs above the text: Summary (each point with ▶ at its time), To do, Translate (line by line)
  const p6 = await open(width, scheme);
  const tabsBar = clean(await p6.getByTestId("tr-tabs").innerText());
  if (tabsBar !== "Text Summary To do Translate") fail(`${tag}: tabs: ${tabsBar}`);
  await p6.getByTestId("tab-summary").click();
  await p6.getByTestId("tab-point").first().waitFor();
  const sp = p6.getByTestId("tab-point");
  if ((await sp.count()) !== 4) fail(`${tag}: ${await sp.count()} summary points`);
  if (!clean(await sp.nth(2).innerText()).startsWith("▶ 0:13 المهندس طلب ألواح 1.2 × 1.2 متر")) fail(`${tag}: summary 3: ${await sp.nth(2).innerText()}`);
  if (!clean(await p6.getByTestId("tab-body").innerText()).includes("every time and number was checked against it.")) fail(`${tag}: no checked line`);
  await sideways(p6, tag + " summary");
  await p6.getByTestId("tr-detail").screenshot({ path: `${out}/transcriber_tabs_${tag}.png` });
  await sp.nth(2).locator(".trtime").click();
  if ((await p6.locator(".trline").count()) !== 0) fail(`${tag}: ▶ in a tab left the tab`);
  await p6.getByTestId("tab-todo").click();
  await p6.getByTestId("tab-point").first().waitFor();
  const td = clean(await p6.getByTestId("tab-point").nth(0).innerText());
  if (!td.startsWith("▶ 0:13") || !td.includes("— Hany")) fail(`${tag}: to do: ${td}`);
  const tdw = clean(await p6.getByTestId("tab-point").nth(2).innerText());
  if (!tdw.startsWith("▶ 0:00") || !tdw.endsWith("a number not in that line") || (await p6.locator(".warn-pt").count()) !== 1) fail(`${tag}: to do flag: ${tdw}`);
  if (!clean(await p6.getByTestId("tab-body").innerText()).includes("1 could not be confirmed (⚠).")) fail(`${tag}: to do count`);
  await p6.getByTestId("tr-detail").screenshot({ path: `${out}/transcriber_todo_flag_${tag}.png` });
  await p6.getByTestId("tab-translate").click();
  await p6.getByTestId("tab-point").first().waitFor();
  const tl = p6.getByTestId("tab-point");
  if ((await tl.count()) !== 4 || !clean(await tl.nth(1).innerText()).startsWith("▶ 0:06 Hany: The ground is soft")) fail(`${tag}: translate: ${await tl.nth(1).innerText()}`);
  await p6.getByTestId("tr-detail").screenshot({ path: `${out}/transcriber_translate_${tag}.png` });
  await p6.getByRole("tab", { name: "Text" }).click();
  if ((await p6.getByTestId("tr-line").count()) !== 4) fail(`${tag}: Text tab didn't come back`);
  await p6.close();
  // TR-U8–U10: a WhatsApp chat as one readable record (W1 + W2 + W3)
  const p3 = await open(width, scheme);
  if ((await p3.getByTestId("cx-item").count()) !== 1) fail(`${tag}: chats in the list`);
  const ci = clean(await p3.getByTestId("cx-item").innerText());
  if (!ci.includes("Site team") || !ci.includes("WhatsApp · 6 messages · 4 voice notes")) fail(`${tag}: chat row: ${ci}`);
  await p3.getByTestId("cx-item").click();
  const counts = clean(await p3.getByTestId("cx-counts").innerText());
  if (counts !== "✓ 6 messages · 3 people · 4 voice notes · 1 with their own file · 1 matched by time · 1 not sure · 1 not found") fail(`${tag}: counts: ${counts}`);
  const voices = p3.getByTestId("cx-voice");
  if ((await voices.count()) !== 4) fail(`${tag}: ${await voices.count()} voice notes`);
  const v0 = clean(await voices.nth(0).innerText());
  if (!v0.startsWith("Ali · 10:03 · 🎤 voice note 0:09") || !v0.includes("أيوه وصل، ابدأ فرد الرجول") || !v0.includes("Matched by time · 6 s apart")) fail(`${tag}: voice 1: ${v0}`);
  if (!clean(await voices.nth(1).innerText()).includes("Its own file · exact")) fail(`${tag}: voice 2`);
  const v2 = clean(await voices.nth(2).innerText());
  if (!v2.includes("Not sure · check by playing") || !v2.includes("Right") || !v2.includes("Wrong")) fail(`${tag}: voice 3: ${v2}`);
  if ((await voices.nth(2).locator(".cxline.edge").count()) !== 1) fail(`${tag}: voice 3 has no thin edge`);
  if ((await voices.nth(1).getByTestId("tr-word").allInnerTexts()).join("|") !== "العربية") fail(`${tag}: voice 2 coloured word`);
  if ((await p3.locator(".trflag").count()) !== 0) fail(`${tag}: an old "not sure" tag is left`);
  if (!clean(await voices.nth(3).innerText()).includes("No file found for this voice note (deleted from the phone?)")) fail(`${tag}: voice 4`);
  const days = await p3.locator(".cxday").allInnerTexts();
  if (days.join("|") !== "7 Dec 2026|8 Dec 2026") fail(`${tag}: days: ${days}`);
  if (!clean(await p3.getByTestId("cx-folder").innerText()).includes("Choose the Voice Notes folder")) fail(`${tag}: folder button`);
  if ((await p3.getByTestId("cx-transcribe").count()) !== 0) fail(`${tag}: transcribe shown with nothing to send`);
  await sideways(p3, tag + " chat");
  await p3.getByTestId("transcriber").screenshot({ path: `${out}/transcriber_whatsapp_${tag}.png` });
  // Right → "Checked by you"; Wrong → no file, with Undo
  await p3.getByTestId("cx-right").click();
  if (!clean(await voices.nth(2).innerText()).includes("Checked by you")) fail(`${tag}: right`);
  // TR-U10: the chat's tabs: Summary / To do / Decisions, each point with the chat's own time
  if (clean(await p3.getByTestId("tr-tabs").innerText()) !== "Chat with text Summary To do Decisions") fail(`${tag}: chat tabs`);
  await p3.getByTestId("tab-decisions").click();
  await p3.getByTestId("tab-point").first().waitFor();
  const dc = clean(await p3.getByTestId("tab-point").nth(0).innerText());
  if (!dc.startsWith("2026-12-07 10:03 مفيش فرد للرجول")) fail(`${tag}: decision: ${dc}`);
  if ((await p3.getByTestId("tab-point").locator("button.trtime").count()) !== 0) fail(`${tag}: a chat time shown as ▶`);
  await sideways(p3, tag + " decisions");
  await p3.getByTestId("cx-detail").screenshot({ path: `${out}/transcriber_decisions_${tag}.png` });
  await p3.close();
}
// TR-U2/U3: a recording in the chat: the exact text above the answer; a long one goes on in the Transcriber
for (const width of [1280, 390]) for (const scheme of ["light", "dark"]) {
  const tag = `${scheme}_${width}`;
  const page = await browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: width === 390 ? 1 : 2, colorScheme: scheme });
  page.on("pageerror", (e) => fail("page error: " + e.message));
  await page.addInitScript((s) => { try { localStorage.setItem("sa_lang", "en"); localStorage.setItem("sa_theme", s); localStorage.removeItem("sa_hear_later"); } catch {} }, scheme);
  await page.goto(base);
  await page.getByTestId("type-box").fill("اكتبلي المكالمة دي وطلعلي المطلوب");
  await page.getByTestId("type-box").press("Enter");
  await page.getByTestId("chat-stop").waitFor({ state: "detached", timeout: 15000 });
  const turn = page.locator(".turn").last();
  const lines = turn.getByTestId("chat-heard-line");
  if ((await lines.count()) !== 4) fail(`${tag} chat: ${await lines.count()} lines`);
  if (!clean(await lines.nth(0).innerText()).startsWith("▶ 0:00 Hany يا باشمهندس")) fail(`${tag} chat line 1: ${await lines.nth(0).innerText()}`);
  if ((await turn.locator(".trline.unsure").count()) !== 1) fail(`${tag} chat: edged lines`);
  if ((await turn.getByTestId("tr-word").allInnerTexts()).join("|") !== "ومتبدأش") fail(`${tag} chat: coloured words`);
  const meta = clean(await turn.getByTestId("chat-heard").innerText());
  if (!meta.includes("Written out on this laptop · 0:27 · Qwen3-ASR 1.7B Q8_0 · nothing sent")) fail(`${tag} chat meta`);
  const ans = clean(await turn.locator(".ans").innerText());
  if (!ans.includes("ألواح خشب 1.2 × 1.2 متر") || !ans.includes("[0:13]")) fail(`${tag} chat answer: ${ans.slice(0, 200)}`);
  if ((await turn.getByTestId("chat-hearing").count()) !== 0) fail(`${tag}: progress left after the text came`);
  await sideways(page, tag + " chat");
  await turn.screenshot({ path: `${out}/transcriber_chat_${tag}.png` });
  // long: keeps going in the Transcriber; the question is kept to be asked again
  await page.getByTestId("chat-input").fill("لخصلي الاجتماع");
  await page.getByTestId("chat-input").press("Enter");
  const later = page.locator(".turn").last().getByTestId("chat-hear-later");
  await later.waitFor({ timeout: 15000 });
  const lt = clean(await later.innerText());
  if (!lt.includes("“Weekly meeting” (48:10) is long") || !lt.includes("Open in Transcriber")) fail(`${tag} later: ${lt}`);
  const kept = await page.evaluate(() => localStorage.getItem("sa_hear_later"));
  if (kept !== JSON.stringify([{ ids: ["p2"], text: "لخصلي الاجتماع" }])) fail(`${tag} later kept: ${kept}`);
  if (await page.getByTestId("chat-stop").count()) fail(`${tag}: chat still busy after "later"`);
  await page.locator(".turn").last().screenshot({ path: `${out}/transcriber_chat_later_${tag}.png` });
  await later.getByTestId("chat-open-transcriber").click();
  await page.getByTestId("transcriber").waitFor();
  if (!clean(await page.getByTestId("tr-detail").locator("h2").innerText()).startsWith("Weekly meeting")) fail(`${tag}: Open in Transcriber didn't open it`);
  await page.close();
}
await browser.close();
console.log(problems ? `${problems} problems` : "transcriber screenshots: all checks pass");
process.exit(problems ? 1 : 0);
})();
