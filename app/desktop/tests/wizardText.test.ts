// W (W-U1–W-U5, Ali's OK 2026-12-06): every line of the first-run wizard, on a 10,000-case generator
// (HARD mode: values not known, 0 MB, half-done and failed downloads, odd GPU names with ™/(R), extra
// spaces and direction marks, Arabic screens, huge and tiny models) checked against a second, separate
// calculation; then a held-out set with new seeds.
import { describe, expect, it } from "vitest";
import { gb } from "../src/format";
import { localDigits } from "../src/i18n";
import type { ItemState } from "../src/models";
import type { Row, WizModel } from "../src/wizardData";
import { canChat, driveChoices, firstLine, leftLine, gpuName, totalLine, guideSteps, minutesLeft, modelsButton, rowNeed, rowValue, shortName, totalBar } from "../src/wizardText";

function rng(seed: number) {
  let a = seed >>> 0;
  return () => { a = (a + 0x6d2b79f5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
}
const pick = <T,>(r: () => number, xs: T[]) => xs[Math.floor(r() * xs.length)];
const int = (r: () => number, lo: number, hi: number) => lo + Math.floor(r() * (hi - lo + 1));

const NAMES: [string, string][] = [
  ["Jais-3-MoVA-36B-A4B Q4_K_M", "Jais-3"], ["Qwen3.8-Flash-Next GSQ-RCO IQ3_S + vision", "Qwen3.8"], ["Gemma 4 31B Q4_K_M + vision", "Gemma"],
  ["  Jais-3 ", "Jais-3"], ["Llama-3.3-70B", "Llama-3.3"], ["Mistral-7B", "Mistral"], ["phi", "phi"], ["Qwen3-Embedding-4B Q8_0", "Qwen3"],
];
const GPUS: [string, string][] = [
  ["AMD Radeon(TM) 8060S Graphics", "AMD Radeon 8060S Graphics"], ["AMD Radeon™ 8060S  Graphics", "AMD Radeon 8060S Graphics"],
  ["NVIDIA GeForce(R) RTX 4060", "NVIDIA GeForce RTX 4060"], ["Intel(R) Arc(TM)", "Intel Arc"], [" Radeon 890M ", "Radeon 890M"],
];
const STATES: ItemState[] = ["missing", "paused", "downloading", "failed", "installed"];

function model(r: () => number, hard: boolean, shape: string[]): WizModel {
  const [name] = pick(r, NAMES);
  const size = hard && r() < 0.1 ? pick(r, [1, 1024, 400_000]) : int(r, 500, 70_000);
  const state = pick(r, STATES);
  const have = state === "installed" ? size : state === "missing" ? 0 : state === "failed" && r() < 0.4 ? 0 : int(r, 1, size - 1 || 1);
  // HARD: a time left over on a paused download must not be used
  const eta = (state === "downloading" && r() < 0.7) || (hard && state === "paused" && r() < 0.2) ? int(r, 0, 20_000) : null;
  shape.push(`${name.trim().slice(0, 4)}${state}${have > 0}${eta != null}${size > 60_000}`);
  return { id: name, name, job: pick(r, ["EgyptianArabic", "General", "Coding"]), size_mb: size, licence: "Apache-2.0", note_en: "", note_ar: "", state, have_mb: have, eta_s: eta, error: state === "failed" ? pick(r, ["checksum", "network", "no_space", "", "weird"]) : "" };
}

function row(r: () => number, hard: boolean, shape: string[]): Row {
  const key = pick(r, ["ram", "gpu", "gpu_mem", "disk"] as const);
  const state = pick(r, ["ok", "low", "unknown"] as const);
  const mb = key === "gpu" || state === "unknown" ? null : hard && r() < 0.15 ? pick(r, [0, 1, 512, 1_048_576 * 4]) : int(r, 1, 700_000);
  const g = pick(r, GPUS);
  const name = key === "gpu" && state !== "unknown" ? (hard && r() < 0.2 ? `‏${g[0]}‏` : g[0]) : null;
  const need = key === "gpu" ? null : int(r, 1, 120_000);
  shape.push(`${key}${state}${mb === null ? "n" : mb < 1024 ? "s" : "b"}`);
  return { key, mb, name, state, need_mb: need };
}

/** The second calculation: whole minutes at 25,000,000 bytes a second. */
const wantMin = (m: WizModel) => Math.max(1, Math.round(((m.size_mb - m.have_mb) * 1_048_576) / 25_000_000 / 60));

function run(seed: number, n: number, hard: boolean) {
  const r = rng(seed);
  const bad: string[] = [];
  const shapes = new Set<string>();
  for (let i = 0; i < n; i++) {
    const lang = pick(r, ["en", "ar"] as const);
    const shape: string[] = [lang];
    const models = Array.from({ length: pick(r, [1, 2, 2, 3]) }, () => model(r, hard, shape));
    const queue = r() < 0.3;
    shape.push(String(queue));
    const rw = row(r, hard, shape);
    shapes.add(shape.join("|"));
    const fail = (what: string) => bad.push(`#${i} ${what}`);
    const d = (s: string) => localDigits(lang, s);

    // the laptop lines: Windows' number exactly, never a guess
    const v = rowValue(lang, rw);
    if (rw.key === "gpu") { if (rw.name ? !v.includes(GPUS.find((g) => rw.name!.includes(g[0]))![1]) : v !== "Not known") fail(`gpu ${rw.name} → ${v}`); }
    else if (rw.mb === null ? v !== "Not known" : !v.includes(d(gb(rw.mb)))) fail(`value ${rw.mb} → ${v}`);
    const need = rowNeed(lang, rw);
    if ((rw.state === "low" && rw.need_mb !== null) !== (need !== "")) fail(`need shown wrongly: ${rw.state} → ${need}`);
    if (need && !need.includes(d(gb(rw.need_mb!)))) fail(`need ${rw.need_mb} → ${need}`);
    if (need && need.endsWith(" free") !== (rw.key === "disk")) fail(`need wording ${rw.key} → ${need}`);

    // the first line: minutes from the second calculation, the measured time when there is one
    const line = firstLine(lang, models);
    const a = models[0], b = models[1];
    if (a.state === "installed") {
      const want = b && b.state !== "installed" ? "You can chat now" : "Both models are here";
      if (!line.startsWith(want)) fail(`installed first → ${line}`);
    } else {
      if (!line.startsWith(`${shortName(a.name)} first (${d(gb(a.size_mb))} GB)`)) fail(`first → ${line}`);
      if (a.state === "downloading" && a.eta_s != null) { if (line.includes("200 Mbit/s")) fail(`measured time ignored → ${line}`); }
      else if (!line.includes(`about ${d(String(wantMin(a)))} min on a 200 Mbit/s line`)) fail(`minutes ${wantMin(a)} → ${line}`);
      if (line.includes("big brain keeps downloading") !== Boolean(b && b.state !== "installed")) fail(`brain part → ${line}`);
    }
    if (/\{\w+\}|undefined|NaN/.test(line + v + need)) fail(`placeholder left: ${line}`);

    // the bar: 100 only when every model is here; never outside 0–100
    const bar = totalBar(models);
    const all = models.every((m) => m.state === "installed");
    if (bar < 0 || bar > 100 || (bar === 100) !== (all || models.every((m) => m.have_mb >= m.size_mb))) fail(`bar ${bar}`);
    // the button: nothing downloads by itself; Pause while running; Continue after a part or a failure
    const btn = modelsButton(models, queue);
    const want = queue ? "pause" : all ? "none" : models.some((m) => m.have_mb > 0 || m.state === "failed") ? "continue" : "download";
    if (btn !== want) fail(`button ${btn} want ${want}`);
    if (canChat(models) !== (a.state === "installed")) fail("can chat");
  }
  return { bad, shapes: shapes.size };
}

describe("W: wizard lines", () => {
  it("10,000 HARD cases match the second calculation", () => {
    const { bad, shapes } = run(20_261_206, 10_000, true);
    console.log(`wizard lines 10k HARD: ${bad.length} wrong; shapes ${shapes} (${(shapes / 100).toFixed(1)} %)`);
    expect(bad.slice(0, 6)).toEqual([]);
    expect(shapes).toBeGreaterThanOrEqual(6_000);
  });
  it("held-out seeds", () => {
    for (const seed of [5, 31_337, 8_080_808]) expect(run(seed, 2_500, true).bad.slice(0, 4)).toEqual([]);
  });
  it("the mock-up example, with the real list's sizes", () => {
    const jais: WizModel = { id: "jais", name: "Jais-3-MoVA-36B-A4B Q4_K_M", job: "EgyptianArabic", size_mb: 21_332, licence: "Apache-2.0", note_en: "", note_ar: "", state: "missing", have_mb: 0, eta_s: null, error: "" };
    const brain: WizModel = { ...jais, id: "brain", name: "Qwen3.8-Flash-Next GSQ-RCO IQ3_S + vision", job: "General", size_mb: 80_610 };
    // B3: both together 101,942 MB = 99.6 GB (exact bytes 106,893,225,600 / 2^30 = 99.55)
    expect(totalLine("en", jais.size_mb + brain.size_mb)).toBe("Total 99.6 GB");
    expect(firstLine("en", [jais, brain])).toBe("Jais-3 first (20.8 GB), so you can chat in about 15 min on a 200 Mbit/s line; the big brain keeps downloading in the background.");
    expect(minutesLeft(jais)).toBe(15);
    expect(guideSteps("en", 64)[2]).toBe("Find “Memory Allocated to GPU” and choose 64 GB.");
    // ASUS's own help page (asus.com/support/FAQ/1051790): MyASUS → Device Settings → General → Power & Performance.
    // The first version said "Customization" (wrong, found 2026-12-06); this keeps it from coming back.
    expect(guideSteps("en", 64)[1]).toBe("Open Device Settings, then General, then Power & Performance.");
    expect(guideSteps("en", 64).join(" ")).not.toMatch(/Customi[sz]ation/);
    expect(rowValue("en", { key: "gpu_mem", mb: 4096, name: null, state: "low", need_mb: 65_536 })).toBe("4 GB");
    expect(rowNeed("en", { key: "gpu_mem", mb: 4096, name: null, state: "low", need_mb: 65_536 })).toBe("Needs 64 GB");
    expect(gpuName("AMD Radeon(TM) 8060S Graphics")).toBe("AMD Radeon 8060S Graphics");
    for (const [full, short] of NAMES) expect(shortName(full)).toBe(short);
    expect(modelsButton([jais, brain], false)).toBe("download");
  });
});

// IN3 + WZ3 (Ali 2026-12-10 "do what's best")
describe("IN3 drive choices and WZ3 what is left", () => {
  it("what is left after each screen", () => {
    expect(leftLine("en", 0)).toBe("Next: Laptop check · Your AI models");
    expect(leftLine("en", 1)).toBe("Next: Your AI models");
    expect(leftLine("en", 2)).toBe("Last step");
  });
  it("10,000 drive lists: only a drive with room that isn't the current one can be picked; the GB shown is the drive's", () => {
    let s = 7;
    const r = () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 2 ** 32; };
    for (let k = 0; k < 10_000; k++) {
      const need = 112_136;
      const drives = Array.from({ length: 1 + Math.floor(r() * 5) }, (_, i) => {
        const free_mb = r() < 0.15 ? null : Math.floor(r() * 1_000_000);
        return { root: String.fromCharCode(67 + i) + ":\\", free_mb, room: free_mb !== null && free_mb >= need, current: false };
      });
      drives[Math.floor(r() * drives.length)].current = r() < 0.9;
      const got = driveChoices("en", { drives });
      got.forEach((c, i) => {
        const d = drives[i];
        expect(c.pickable).toBe(d.room && !d.current);
        expect(c.text.startsWith(d.root)).toBe(true);
        if (d.free_mb === null) expect(c.text).toContain("free space not known");
        else expect(c.text).toContain(`${gb(d.free_mb)} GB free`);
        expect(c.text.includes("not enough")).toBe(d.free_mb !== null && !d.room);
        expect(c.text.endsWith(" · now")).toBe(d.current);
      });
    }
  });
});
