// W: every line of the first-run wizard is made here from exact numbers, so tests can check each word and
// number without a window. Sizes like the Models screen (gb(): 1024 MB = 1 GB).
import { gb } from "./format";
import { t, type Key, type Lang } from "./i18n";
import { etaText } from "./modelsText";
import type { Row, WizModel } from "./wizardData";

/** A 200 Mbit/s line moves 25,000,000 bytes a second: the guess until a real speed is measured. */
export const GUESS_BPS = 25_000_000;
const MIB = 1_048_576;

export const rowLabel = (lang: Lang, key: Row["key"]) => t(lang, `wiz.row.${key}` as Key);

/** Windows' own name, without the ™/® marks ("AMD Radeon 8060S Graphics"). */
export const gpuName = (name: string) => name.replace(/\((TM|R|C)\)|[™®©]/gi, "").replace(/\s+/g, " ").trim();

/** "128 GB", "AMD Radeon 8060S Graphics" or "Not known" (never guessed). */
export function rowValue(lang: Lang, r: Row): string {
  if (r.key === "gpu") return r.name && gpuName(r.name) ? gpuName(r.name) : t(lang, "wiz.unknown");
  return r.mb == null ? t(lang, "wiz.unknown") : t(lang, "wiz.gb", { n: gb(r.mb) });
}

/** Under a line that is too low: what it needs. */
export function rowNeed(lang: Lang, r: Row): string {
  if (r.state !== "low" || r.need_mb == null) return "";
  return t(lang, r.key === "disk" ? "wiz.needFree" : "wiz.need", { n: gb(r.need_mb) });
}

/** W-U2: the MyASUS guide, one step at a time; the target comes from the one shared constant. */
export function guideSteps(lang: Lang, targetGb: number): string[] {
  return [t(lang, "wiz.step1"), t(lang, "wiz.step2"), t(lang, "wiz.step3", { n: targetGb }), t(lang, "wiz.step4")];
}

/** The model's short name: "Jais-3-MoVA-36B-A4B Q4_K_M" → "Jais-3", "Qwen3.8-Flash-Next …" → "Qwen3.8". */
export function shortName(name: string): string {
  const m = name.trim().match(/^[^\s-]+(-\d+(\.\d+)?(?=[-\s]|$))?/);
  return m ? m[0] : name.trim();
}

/** Whole minutes to fetch what is left, at least 1. */
export function minutesLeft(m: WizModel, bps = GUESS_BPS): number {
  const left = Math.max(0, m.size_mb - m.have_mb) * MIB;
  return Math.max(1, Math.round(left / bps / 60));
}

/** W-U4: "Jais-3 first (20.8 GB), so you can chat in about 15 min on a 200 Mbit/s line; …". */
export function firstLine(lang: Lang, models: WizModel[]): string {
  const [a, b] = models;
  if (!a) return "";
  if (a.state === "installed") return b && b.state !== "installed" ? t(lang, "wiz.canChatNow", { brain: shortName(b.name) }) : t(lang, "wiz.allReady");
  const rest = b && b.state !== "installed" ? t(lang, "wiz.thenBrain") : "";
  if (a.state === "downloading" && a.eta_s != null) return t(lang, "wiz.firstEta", { name: shortName(a.name), size: gb(a.size_mb), eta: etaText(lang, a.eta_s), rest });
  return t(lang, "wiz.first", { name: shortName(a.name), size: gb(a.size_mb), min: minutesLeft(a), rest });
}

/** The bar under the models: everything fetched / everything, rounded down (100 only when all is here). */
export function totalBar(models: WizModel[]): number {
  const size = models.reduce((s, m) => s + m.size_mb, 0);
  const have = models.reduce((s, m) => s + (m.state === "installed" ? m.size_mb : Math.min(m.have_mb, m.size_mb)), 0);
  return size > 0 ? Math.min(100, Math.floor((have / size) * 100)) : 0;
}

export const totalLine = (lang: Lang, totalMb: number) => t(lang, "wiz.total", { n: gb(totalMb) });

/** The role in plain words: "Arabic, fast" / "Big brain, also reads photos". */
export const roleOf = (lang: Lang, job: string) => t(lang, job === "EgyptianArabic" ? "wiz.role.arabic" : job === "General" ? "wiz.role.brain" : "wiz.role.other");

/** Ali can start chatting once the first model is in. */
export const canChat = (models: WizModel[]) => models.length > 0 && models[0].state === "installed";

/** Which button the models screen shows. */
export function modelsButton(models: WizModel[], queue: boolean): "download" | "pause" | "continue" | "none" {
  if (queue) return "pause";
  if (models.every((m) => m.state === "installed")) return "none";
  return models.some((m) => m.have_mb > 0 || m.state === "failed") ? "continue" : "download";
}

/** WZ3 (Ali 2026-12-10): under the step bar, what is still to come. */
export function leftLine(lang: Lang, step: number): string {
  const names = (["wiz.s1", "wiz.s2", "wiz.s3"] as const).slice(step + 1).map((k) => t(lang, k));
  return names.length ? t(lang, "wiz.left", { list: names.join(" · ") }) : t(lang, "wiz.lastStep");
}

/** IN3: one line per drive. A drive without room (or with unknown free space) can't be picked; the current one
 * is marked "now" and isn't offered again. */
export function driveChoices(lang: Lang, p: { drives: { root: string; free_mb: number | null; room: boolean; current: boolean }[] }) {
  return p.drives.map((d) => ({
    root: d.root,
    pickable: d.room && !d.current,
    text: d.root + " · " + (d.free_mb === null ? t(lang, "wiz.placeUnknown") : t(lang, d.room ? "wiz.placeRoom" : "wiz.placeNoRoom", { free: gb(d.free_mb) }))
      + (d.current ? " · " + t(lang, "wiz.placeHere") : ""),
  }));
}
