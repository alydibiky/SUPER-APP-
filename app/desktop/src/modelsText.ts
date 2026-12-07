// Every sentence on the Models screen is made here, in one place, from exact numbers. The screen only
// draws what these functions return, so tests can check every word and number without a window.
import { gb } from "./format";
import { localDigits, t, type Key, type Lang } from "./i18n";
import type { Decision, Item, Job, Plan, View } from "./models";

export type Tone = "ok" | "work" | "calm" | "warn";

export const JOB_ORDER: Job[] = ["General", "EgyptianArabic", "Search", "Photos", "SecondOpinion", "Coding"];

export const jobLabel = (lang: Lang, job: Job) => t(lang, `job.${job}` as Key);

/** What a model is for: its jobs, or "helps Search" for a helper. */
export function itemRole(lang: Lang, it: Item, items: Item[]): string {
  if (it.helper_of) {
    const boss = items.find((x) => x.id === it.helper_of);
    const bossJob = boss ? JOB_ORDER.find((j) => boss.jobs.includes(j)) : undefined;
    return t(lang, "mdl.helper", { job: bossJob ? jobLabel(lang, bossJob) : boss?.name ?? it.name });
  }
  const jobs = JOB_ORDER.filter((j) => it.jobs.includes(j));
  // A model with no job (allowed by the list) is called by its own name, never shown blank.
  // Only the first General model is "the Brain"; a later one (Qwen4, 2026-12-07) is the second choice.
  const second = (j: Job) => j === "General" && items.findIndex((x) => x.jobs.includes("General")) < items.indexOf(it) && items.indexOf(it) >= 0;
  return jobs.length ? jobs.map((j) => (second(j) ? t(lang, "job.General2") : jobLabel(lang, j))).join(" + ") : it.name;
}

/** Share done, 0–100, rounded DOWN so it only says 100 % when every byte is there. */
export function pct(have: number, size: number): number {
  if (!Number.isFinite(have) || !Number.isFinite(size) || size <= 0 || have <= 0) return 0;
  return Math.min(100, Math.floor((have / size) * 100));
}

/** "1 h 5 min", "7 min 3 s", "40 s". */
export function etaText(lang: Lang, secs: number): string {
  const s = Math.max(0, Math.ceil(secs));
  const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60), r = s % 60;
  if (h > 0) return t(lang, "eta.hm", { h, m });
  if (m > 0) return t(lang, "eta.ms", { m, s: r });
  return t(lang, "eta.s", { s: r });
}

const FAIL: Record<string, Key> = { no_space: "fail.no_space", checksum: "fail.checksum", size: "fail.size", network: "fail.network", disk: "fail.disk", move: "fail.move", old: "fail.old" };

/** The status chip of one model. */
export function stateChip(lang: Lang, it: Pick<Item, "state" | "have_mb" | "size_mb" | "eta_s" | "error">): { text: string; tone: Tone } {
  switch (it.state) {
    case "loaded": return { text: t(lang, "st.loaded"), tone: "ok" };
    case "loading": return { text: t(lang, "st.loading"), tone: "work" };
    case "installed": return { text: t(lang, "st.installed"), tone: "calm" };
    case "downloading": {
      const p = pct(it.have_mb, it.size_mb);
      return { text: it.eta_s != null ? t(lang, "st.downloadingEta", { p, eta: etaText(lang, it.eta_s) }) : t(lang, "st.downloading", { p }), tone: "work" };
    }
    case "paused": return { text: t(lang, "st.paused", { have: gb(it.have_mb), size: gb(it.size_mb) }), tone: "calm" };
    case "failed": return { text: t(lang, FAIL[it.error] ?? "fail.disk"), tone: "warn" };
    default: return { text: t(lang, "st.missing"), tone: "warn" };
  }
}

const nameOf = (items: Item[], id: string) => items.find((x) => x.id === id)?.name ?? id;

/** "Right now": what is in memory. */
export function nowLine(lang: Lang, items: Item[]): string {
  const inMem = items.filter((x) => x.state === "loaded");
  if (inMem.length === 0) return t(lang, "now.none");
  return t(lang, "now.list", { list: inMem.map((x) => itemRole(lang, x, items)).join(lang === "ar" ? "، " : ", ") });
}

/** "Next": what the app will use for one job, and what it unloads first. Code decided it; this only says it. */
export function planLine(lang: Lang, plan: Plan, items: Item[]): string {
  const job = jobLabel(lang, plan.job);
  if (plan.error === "nothing_downloaded") return t(lang, "plan.nothing", { job });
  if (plan.error === "nothing_fits") return t(lang, "plan.nofit", { job });
  if (plan.error === "manual_too_big") return t(lang, "plan.manualTooBig", { job });
  const model = nameOf(items, plan.model ?? "");
  const base = t(lang, plan.why === "manual" ? "plan.manual" : plan.why === "fallback" ? "plan.fallback" : "plan.best", { job, model });
  if (plan.unload.length === 0) return base;
  return base + " " + t(lang, "plan.unload", { list: plan.unload.map((u) => nameOf(items, u)).join(lang === "ar" ? "، " : ", ") });
}

/** The one ask-first suggestion to show: the first job (screen order) whose best model is missing. */
export function suggestion(view: View, hidden: string[]): { job: Job; item: Item } | null {
  for (const job of JOB_ORDER) {
    const plan = view.plans.find((p) => p.job === job);
    if (!plan?.suggest || hidden.includes(plan.suggest)) continue;
    const item = view.items.find((x) => x.id === plan.suggest);
    if (item && (item.state === "missing" || item.state === "failed" || item.state === "paused")) return { job, item };
  }
  return null;
}

export const askLine = (lang: Lang, job: Job, it: Item) => t(lang, "ask.q", { job: jobLabel(lang, job), model: it.name, size: gb(it.size_mb) });
export const licenceLine = (lang: Lang, it: Pick<Item, "licence" | "note_en" | "note_ar">) => t(lang, "ask.licence", { licence: it.licence, note: lang === "ar" ? it.note_ar : it.note_en });

/** One line of "What the app decided". */
export function logLine(lang: Lang, d: Decision, items: Item[]): string {
  const model = d.model ? nameOf(items, d.model) : "";
  switch (d.kind) {
    case "download_started": return d.detail.startsWith("resume:") ? t(lang, "log.resumed", { model, have: gb(Number(d.detail.slice(7)) || 0) }) : t(lang, "log.started", { model });
    case "download_paused": return t(lang, "log.paused", { model, have: gb(Number(d.detail) || 0) });
    case "download_failed": return t(lang, "log.failed", { model, why: t(lang, FAIL[d.detail.split(":")[0]] ?? "fail.disk") });
    case "arrived": return t(lang, "log.arrived", { model });
    case "engine_restarted": return t(lang, "log.restarted", { model });
    case "picked": return t(lang, "log.picked", { model });
    case "automatic": return t(lang, "log.automatic");
    case "manager": {
      // detail "General>EgyptianArabic": code's guess > the job the loaded model gave
      const to = d.detail.split(">")[1] as Job | undefined;
      return t(lang, "log.manager", { model: model || "—", job: to && (JOB_ORDER as string[]).includes(to) ? jobLabel(lang, to) : "—" });
    }
    case "old_kept": return t(lang, "log.oldKept", { model, size: gb(Number(d.detail) || 0) });
    case "answered": return t(lang, "log.answered", { model });
    case "unloaded": return t(lang, "log.unloaded", { model: d.model.split(", ").map((m) => nameOf(items, m)).join(lang === "ar" ? "، " : ", ") });
    case "answer_failed": return t(lang, "log.answerFailed", { model: model || "—" });
    default: return d.kind;
  }
}

/** mm:ss since the app opened, in the language's digits. */
export function clock(lang: Lang, ms: number): string {
  const s = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60), r = s % 60;
  const two = (v: number) => String(v).padStart(2, "0");
  return localDigits(lang, (h > 0 ? `${h}:` : "") + `${two(m)}:${two(r)}`);
}
