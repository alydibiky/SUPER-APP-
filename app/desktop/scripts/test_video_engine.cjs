// VI1 engine, for real in Chromium (WebCodecs): a 10 s source where every frame carries its number as 10 black/white
// blocks, sound with a silence at 4.0–5.5 s; then probe, loudness, and a cut (1–3 s + 6–8.5 s) to a vertical
// 360×640 frame with an Arabic subtitle. The new video's frames are read back: the right source frames, in order.
// Usage: npx vite --port 1420, then node scripts/test_video_engine.cjs
const { chromium } = require("playwright");
(async () => {
const base = process.env.SHOT_URL ?? "http://localhost:1420/";
const browser = await chromium.launch();
const page = await browser.newPage();
page.on("pageerror", (e) => console.error("page error: " + e.message));
await page.goto(base);
await page.waitForLoadState("networkidle");
await page.waitForTimeout(1500);  // Vite may reload once after preparing new packages
await page.goto(base);
await page.waitForLoadState("networkidle");
const r = await page.evaluate(async () => {
  const E = await import("/src/videoEngine.ts");
  const S = await import("/tests/browser/videoSource.ts");
  const src = await S.makeSource();
  // ---- probe + loudness
  const info = await E.probe(src);
  const loud = await E.loudness(src, 0.05);
  const quiet = loud.rms.map((v, i) => [i * 0.05, v]).filter(([, v]) => v < 0.02).map(([t]) => t);
  // ---- the cut
  const edit = { parts: [{ from: 1, to: 3 }, { from: 6, to: 8.5 }], total: 4.5, size: { w: 360, h: 640, kbps: 1500 }, subtitles: [{ from: 0.5, to: 1.5, text: "الونش وصل الموقع" }], logo: "", texts: [{ from: 0, to: 1, text: "Sokhna lift" }], music: false, understood: [], crop: [218, 0, 202, 360] };
  const out = await E.render(src, edit);
  // ---- read the new video back
  const got = await E.probe(out.buffer);
  const p = await E.parse(out.buffer);
  const frames = [];
  const dec = new VideoDecoder({ output: (f) => {
    const cv2 = new OffscreenCanvas(f.displayWidth, f.displayHeight), x = cv2.getContext("2d"); x.drawImage(f, 0, 0);
    // the blocks: source x 280–360 → crop 218..420 → output (280-218)/202*360 … (360-218)/202*360 = 110 … 253; y: 36 px rows → ×640/360
    let n = 0; for (let b = 0; b < 10; b++) { const px = x.getImageData(180, Math.round((b * 36 + 18) * 640 / 360), 1, 1).data; if (px[0] > 128) n |= 1 << b; }
    frames.push([f.timestamp / 1e6, n]); f.close(); }, error: (e) => { throw e; } });
  dec.configure({ codec: p.video.codec, codedWidth: p.info.width, codedHeight: p.info.height, description: p.video.description });
  for (const s of p.video.samples) dec.decode(new EncodedVideoChunk({ type: s.is_sync ? "key" : "delta", timestamp: Math.round(s.cts * 1e6 / p.video.timescale), data: s.data }));
  await dec.flush();
  frames.sort((a, b) => a[0] - b[0]);
  const outLoud = await E.loudness(out.buffer, 0.05);
  return { info, quietFrom: quiet[0], quietTo: quiet[quiet.length - 1], quietN: quiet.length, got, frames, outSecs: outLoud.rms.length * 0.05, map: [E.mapTime(1.0, edit.parts), E.mapTime(6.0, edit.parts), E.mapTime(4.0, edit.parts)] };
});
let problems = 0;
const ok = (c, m) => { if (!c) { problems++; console.error("✗ " + m); } else console.log("✓ " + m); };
ok(Math.abs(r.info.duration - 10) < 0.05 && r.info.width === 640 && r.info.height === 360 && Math.abs(r.info.fps - 30) < 0.5 && r.info.hasAudio, `source probed: ${r.info.duration.toFixed(2)} s, ${r.info.width}×${r.info.height}, ${r.info.fps.toFixed(1)} fps, sound ${r.info.hasAudio}`);
ok(r.quietFrom >= 3.95 && r.quietFrom <= 4.1 && r.quietTo >= 5.35 && r.quietTo < 5.55, `silence found at ${r.quietFrom?.toFixed(2)}–${(r.quietTo + 0.05).toFixed(2)} s (made at 4.00–5.50)`);
ok(JSON.stringify(r.map) === JSON.stringify([0, 2, null]), `times map: 1 s → 0, 6 s → 2, 4 s → cut out (${JSON.stringify(r.map)})`);
ok(r.got.width === 360 && r.got.height === 640, `new frame ${r.got.width}×${r.got.height} (vertical)`);
ok(Math.abs(r.got.duration - 4.5) < 0.1, `new length ${r.got.duration.toFixed(2)} s (planned 4.5)`);
ok(Math.abs(r.frames.length - 135) <= 2, `${r.frames.length} frames (4.5 s × 30 = 135)`);
const want = (t) => Math.round((t < 2 ? 1 + t : 6 + (t - 2)) * 30);
const wrong = r.frames.filter(([t, n]) => Math.abs(n - want(t)) > 1);
ok(wrong.length === 0, `every frame is the right source frame (first ${r.frames[0]?.[1]} = 1.0 s, at 2.0 s → ${r.frames.find(([t]) => t >= 2)?.[1]} = 6.0 s)${wrong.length ? " wrong: " + JSON.stringify(wrong.slice(0, 5)) : ""}`);
ok(Math.abs(r.outSecs - 4.5) < 0.15, `new sound ${r.outSecs.toFixed(2)} s`);
await browser.close();
console.log(problems ? `${problems} problem(s)` : "video engine: all checks passed");
process.exit(problems ? 1 : 0);
})();
