// Every line the skills screens show (K-U1–U5), from i18n, so both languages are tested together.
import { localDigits, t, type Key, type Lang } from "./i18n";
import type { ToolNote } from "./chat";
import { keepsInSight } from "./toolsText";

export interface SkillStep { step: string; name: string; detail: string }

const LTR = (s: string) => "⁨" + s + "⁩"; // names and paths stay left-to-right inside Arabic

/** One line in the answer's steps: reading a skill, one of its files, or scripts waiting for the code box. */
export function skillStepLine(lang: Lang, s: SkillStep): string {
  if (s.step === "skipped") return t(lang, "skills.step.skipped", { name: LTR(s.name) });
  if (s.step === "file") return t(lang, "skills.step.file", { file: LTR(s.detail), name: LTR(s.name) });
  if (s.step === "scripts_ready") return t(lang, "skills.step.scripts_ready", { name: LTR(s.name) });
  if (s.step === "scripts_wait") return t(lang, "skills.step.scripts", { name: LTR(s.name) });
  return t(lang, "skills.step.read", { name: LTR(s.name) });
}

const ERR = ["no_header", "no_name", "bad_name", "no_description", "description_long", "too_big", "repeated", "not_zip", "no_skill_file", "two_skills", "too_many_files", "unsafe_path", "not_found", "disk", "preview_zip"];

/** A refused upload or save, in plain words. `exists:` is not an error: the screen asks "Replace?". */
export function skillError(lang: Lang, code: string): string {
  const [kind, rest = ""] = code.split(/:(.*)/s);
  if (kind === "bad") return t(lang, "skills.err.bad", { why: t(lang, ("skills.why." + (ERR.includes(rest) ? rest : "no_header")) as Key) });
  if (kind === "built_in") return t(lang, "skills.err.built_in", { name: LTR(rest) });
  if (kind === "exists") return t(lang, "skills.replaceAsk", { name: LTR(rest) });
  return t(lang, ("skills.err." + (ERR.includes(kind) ? kind : "disk")) as Key);
}

/** "exists:<name>" → the name (the screen then asks Replace?). */
export const existsName = (code: string) => (code.startsWith("exists:") ? code.slice(7) : null);

/** Under a skill's name: its extra files and scripts. */
export function skillMeta(lang: Lang, files: string[], scripts: boolean): string[] {
  const out: string[] = [];
  if (files.length) out.push(t(lang, "skills.files", { n: localDigits(lang, String(files.length)) }));
  if (scripts) out.push(t(lang, "skills.scripts"));
  return out;
}

/** The answer without the ```skill block the skill creator wrote: the card below shows that block
 * (left-to-right, so Arabic text can't flip its English lines). Everything else stays word for word. */
export function withoutSkillBlock(answer: string): string {
  const m = [...answer.matchAll(/```(?:skill|skill\.md)[ \t]*\r?\n[\s\S]*?\r?\n```/gi)];
  if (!m.length) return answer;
  const last = m[m.length - 1];
  return (answer.slice(0, last.index) + answer.slice(last.index! + last[0].length)).replace(/(\r?\n)(?:\r?\n){2,}/g, "$1$1").trim();
}

// ---------- SK-U3 / SK-U5 / SK-U6 (Ali's picks 2026-12-09: SL3, SP2, SA4, SC3) ----------

export const GROUPS = ["work", "papers", "learning", "other"] as const;

/** SL3: skills in their groups (Work · Papers · Learning · Other), each group by name; empty groups left out. */
export function groupSkills<T extends { name: string; group: string }>(rows: T[]): { group: string; rows: T[] }[] {
  const known = (g: string) => ((GROUPS as readonly string[]).includes(g) ? g : "other");
  return GROUPS.map((g) => ({ group: g as string, rows: rows.filter((r) => known(r.group) === g).sort((a, b) => a.name.localeCompare(b.name)) })).filter((x) => x.rows.length > 0);
}

/** Bytes in plain words: "812 B", "3.1 KB", "4.2 MB". */
export function sizeText(lang: Lang, n: number): string {
  const s = n < 1024 ? `${n} B` : n < 1024 * 1024 ? `${(n / 1024).toFixed(1)} KB` : `${(n / 1024 / 1024).toFixed(1)} MB`;
  return localDigits(lang, s);
}

export interface CheckRow { label: string; value: string; ok: boolean; ask?: boolean }

/** SK-U6: the check card's rows (name ✓, description ✓, size ✓, programs → asks, works in Claude). */
export function checkRows(lang: Lang, c: { name: string; desc_chars: number; md_bytes: number; total_bytes: number; files: string[]; programs: string[]; claude_fix: boolean }): CheckRow[] {
  const n = (x: number) => localDigits(lang, x.toLocaleString("en-US"));
  const more = c.files.length;
  return [
    { label: t(lang, "skills.check.name"), value: LTR(c.name), ok: true },
    { label: t(lang, "skills.check.description"), value: t(lang, "skills.check.descN", { n: n(c.desc_chars) }), ok: c.desc_chars >= 1 && c.desc_chars <= 1024 },
    { label: t(lang, "skills.check.size"), value: more ? t(lang, "skills.check.sizeAll", { size: sizeText(lang, c.md_bytes), all: sizeText(lang, c.total_bytes), n: n(more) }) : t(lang, "skills.check.sizeN", { size: sizeText(lang, c.md_bytes) }), ok: c.md_bytes <= 256 * 1024 },
    c.programs.length
      ? { label: t(lang, "skills.check.programs"), value: t(lang, "skills.check.programsAsk", { list: c.programs.map(LTR).join(", ") }), ok: true, ask: true }
      : { label: t(lang, "skills.check.programs"), value: t(lang, "skills.check.none"), ok: true },
    { label: t(lang, "skills.check.claude"), value: t(lang, c.claude_fix ? "skills.check.claudeFix" : "skills.check.claudeOk"), ok: true },
  ];
}

/** SK-U3: the skills the answer read (each once, in order) — the chips under the answer. */
export function usedSkills(steps: SkillStep[] | undefined): string[] {
  const out: string[] = [];
  for (const s of steps ?? []) if (s.step === "read" && !out.includes(s.name)) out.push(s.name);
  return out;
}

/** SK-U3: "Answered without …" names (after Not this skill). */
export const skippedSkills = (steps: SkillStep[] | undefined) => (steps ?? []).filter((s) => s.step === "skipped").map((s) => s.name);

/** SK-U3: the folded steps line: "✓ 3 steps" when done, "Working: 2 steps so far" while it works. */
/** A tool step that is a result Ali must see (a maths result, a made file, new copies of his files, Excel sources)
 * a change to his data with an Undo (remembered, forgot, saved assistant), or one that went wrong: these stay outside
 * the folded steps box. */
export const stepShown = (n: ToolNote, done: boolean) => done && keepsInSight(n);

/** How many steps fold under "✓ N steps" (kept from the helper's version, 2026-12-10 merge; foldSteps().n is what the
 *  chat uses). */
export const stepCount = (skills?: unknown[] | null, tools?: unknown[] | null) => (skills?.length ?? 0) + (tools?.length ?? 0);

/** Ali's pick (2026-12-10, "do what's best"): like Claude, every answer's steps fold into one "✓ N steps" line once the
 * answer is done, open while it works. Results and failed steps are never folded away: they stay below the line.
 * Returns which tool steps go in the box and which are shown; box = false means there is nothing to fold. */
export function foldSteps(skills: SkillStep[] | undefined, tools: { note: ToolNote; done: boolean }[], working: boolean) {
  const sk = skills ?? [];
  const shown = working ? [] : tools.map((x, i) => (stepShown(x.note, x.done) ? i : -1)).filter((i) => i >= 0);
  const folded = tools.map((_, i) => i).filter((i) => !shown.includes(i));
  // "↷ Answered without the skill …" answers Ali's own "Not this skill" press: shown, never folded away
  const skillsShown = working ? [] : sk.map((x, i) => (x.step === "skipped" ? i : -1)).filter((i) => i >= 0);
  const skillsFolded = sk.map((_, i) => i).filter((i) => !skillsShown.includes(i));
  const n = skillsFolded.length + folded.length;
  return { box: n > 0, folded, shown, skillsFolded, skillsShown, n };
}

export const stepsSummary = (lang: Lang, n: number, done: boolean) => t(lang, done ? "skills.steps.done" : "skills.steps.working", { n: localDigits(lang, String(n)) });

/** SP2 About: where it came from. */
export function sourceLine(lang: Lang, source: string): string {
  // Skills from the bundled library are saved as "library:<collection>" (skills_store.rs install_library).
  if (source.startsWith("library:")) return t(lang, "skills.src.library" as Key, { col: source.slice(8) || "?" });
  return t(lang, ("skills.src." + (["built_in", "file", "zip", "folder", "chat"].includes(source) ? source : "none")) as Key);
}

/** SK-U5 "Edit with the AI": the chat message that opens the skill creator on this skill. */
export const editMessage = (lang: Lang, name: string) => t(lang, "skills.editMsg", { name });
