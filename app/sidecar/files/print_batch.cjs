// Test helper only (not shipped): prints every case_*.html in a folder to case_*.pdf with ONE browser,
// the same engine the app uses, so 10,000 generated PDFs take minutes instead of hours.
// Usage: NODE_PATH=$(npm root -g) node print_batch.cjs <dir> [parallel]
const fs = require("fs");
const path = require("path");
const { chromium } = require("playwright");
(async () => {
  const dir = process.argv[2];
  const par = Number(process.argv[3] || 6);
  const files = fs.readdirSync(dir).filter((f) => /^case_\d+\.html$/.test(f)).sort();
  const browser = await chromium.launch();
  let next = 0, done = 0, bad = 0;
  async function worker() {
    const page = await browser.newPage();
    while (next < files.length) {
      const f = files[next++];
      const out = path.join(dir, f.replace(/\.html$/, ".pdf"));
      try {
        await page.goto("file://" + path.resolve(dir, f));
        await page.evaluate(() => document.fonts.ready);
        await page.pdf({ path: out, preferCSSPageSize: true, printBackground: true });
      } catch (e) { bad++; }
      done++;
    }
    await page.close();
  }
  await Promise.all(Array.from({ length: par }, worker));
  await browser.close();
  console.log(`printed ${done - bad} of ${files.length}`);
})();
