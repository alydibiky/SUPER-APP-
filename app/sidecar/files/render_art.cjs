// DS4 (dev helper, not shipped): render the vendored icons and crane drawings to black-on-transparent PNGs.
// Run once when the art changes: NODE_PATH=$(npm root -g) node render_art.cjs
const fs = require("fs");
const path = require("path");
const { chromium } = require("playwright");
const ART = path.join(__dirname, "art");
(async () => {
  const out = path.join(ART, "png");
  fs.mkdirSync(out, { recursive: true });
  const b = await chromium.launch();
  const p = await b.newPage();
  const jobs = [];
  for (const f of fs.readdirSync(path.join(ART, "lucide")).filter((f) => f.endsWith(".svg"))) jobs.push(["lucide", f, 256, 256]);
  for (const f of fs.readdirSync(path.join(ART, "crane")).filter((f) => f.endsWith(".svg"))) jobs.push(["crane", f, 640, 0]);
  for (const [dir, f, w, h] of jobs) {
    let svg = fs.readFileSync(path.join(ART, dir, f), "utf8").replace(/currentColor/g, "#000");
    const vb = svg.match(/viewBox="([\d.\s-]+)"/)[1].trim().split(/\s+/).map(Number);
    const H = h || Math.round((w * vb[3]) / vb[2]);
    svg = svg.replace(/\swidth="24"\s+height="24"/, "").replace(/<svg/, `<svg width="${w}" height="${H}"`);
    await p.setViewportSize({ width: w, height: H });
    await p.setContent(`<html><body style="margin:0;background:transparent">${svg}</body></html>`);
    await p.screenshot({ path: path.join(out, (dir === "crane" ? "crane-" : "") + f.replace(".svg", ".png")), omitBackground: true });
  }
  await b.close();
  console.log(`rendered ${jobs.length}`);
})();
