// T1 tester build: packs the built screens (dist/) into a signed bundle for the tester installer.
//
//   node scripts/screens_bundle.cjs <out.zip> <commit>
//   env SCREENS_SIGNING_KEY = the build server's private key (PEM, from GitHub's secret store)
//
// The bundle: manifest.json (every file with size + SHA-256, the commit, the screens' API level),
// manifest.sig (Ed25519 over manifest.json's exact bytes, hex) and dist/**. The app accepts it only
// if the signature matches the public key built into it (src-tauri/src/tester.rs checks everything).
// The private key is written to a temporary file with owner-only rights and deleted at once.
"use strict";
const fs = require("fs");
const path = require("path");
const crypto = require("crypto");
const { execFileSync } = require("child_process");

const [out, commit] = process.argv.slice(2);
if (!out || !/^[0-9a-f]{7,40}$/.test(commit || "")) { console.error("usage: screens_bundle.cjs <out.zip> <commit (hex)>"); process.exit(2); }
const pem = process.env.SCREENS_SIGNING_KEY;
if (!pem || !pem.includes("PRIVATE KEY")) { console.error("SCREENS_SIGNING_KEY is not set"); process.exit(3); }

const here = path.resolve(__dirname, "..");
const dist = path.join(here, "dist");
// the API level comes from the Rust side, so both always agree
const api = Number((fs.readFileSync(path.join(here, "src-tauri/src/tester.rs"), "utf8").match(/pub const SCREENS_API: u32 = (\d+);/) || [])[1]);
if (!Number.isInteger(api)) { console.error("SCREENS_API not found"); process.exit(4); }

const files = [];
(function walk(dir) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name))) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) walk(p);
    else if (e.isFile()) {
      const b = fs.readFileSync(p);
      files.push({ path: "dist/" + path.relative(dist, p).split(path.sep).join("/"), size: b.length, sha256: crypto.createHash("sha256").update(b).digest("hex") });
    } else { console.error("not a plain file: " + p); process.exit(5); }
  }
})(dist);
if (!files.some((f) => f.path === "dist/index.html")) { console.error("dist/index.html missing: build the screens first"); process.exit(6); }

const work = fs.mkdtempSync(path.join(require("os").tmpdir(), "screens-"));
const manifest = Buffer.from(JSON.stringify({ commit, built: new Date().toISOString().replace(/\.\d+Z$/, "Z"), api, files }, null, 2));
fs.writeFileSync(path.join(work, "manifest.json"), manifest);
const key = crypto.createPrivateKey(pem);
if (key.asymmetricKeyType !== "ed25519") { console.error("the signing key must be Ed25519"); process.exit(7); }
fs.writeFileSync(path.join(work, "manifest.sig"), crypto.sign(null, manifest, key).toString("hex"));
fs.cpSync(dist, path.join(work, "dist"), { recursive: true });
const abs = path.resolve(out);
if (fs.existsSync(abs)) fs.rmSync(abs);
execFileSync("zip", ["-q", "-X", "-r", abs, "manifest.json", "manifest.sig", "dist"], { cwd: work });
fs.rmSync(work, { recursive: true, force: true });
console.log(`screens bundle: ${files.length} files, api ${api}, commit ${commit} → ${out}`);
