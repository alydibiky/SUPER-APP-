// Every line the skills screens show (K-U1–U5), from i18n, so both languages are tested together.
import { localDigits, t, type Key, type Lang } from "./i18n";

export interface SkillStep { step: string; name: string; detail: string }

const LTR = (s: string) => "⁨" + s + "⁩"; // names and paths stay left-to-right inside Arabic

/** One line in the answer's steps: reading a skill, one of its files, or scripts waiting for the code box. */
export function skillStepLine(lang: Lang, s: SkillStep): string {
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
