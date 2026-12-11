// Talks to the Rust skills store (src-tauri/src/skills_store.rs, K-U1–U5). Outside the app (browser
// previews and screenshots) a clearly labelled preview list is used: the real built-in skill creator
// plus one example skill.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";
import creatorMd from "../src-tauri/skills/skill-creator/SKILL.md?raw";

export interface SkillRow {
  name: string; description: string; built_in: boolean; on: boolean; files: string[]; has_scripts: boolean;
  /** SK-U5: work | papers | learning | other */ group: string;
  /** built_in | file | zip | folder | chat | "" */ source: string;
  /** SKILL.md bytes */ size: number;
  /** files that could run (only in the code box, after Ali allows) */ programs: string[];
}
/** SK-U6: what the check card shows before anything is saved. */
export interface SkillCheck { name: string; description: string; desc_chars: number; md_bytes: number; total_bytes: number; files: string[]; programs: string[]; exists: boolean; text: string; /** quotes added so Claude can read the header */ claude_fix: boolean }
/** SK-U5 "Used in": one question whose answer read the skill. */
export interface SkillUse { chat: string; title: string; updated_ms: number; turn: number; question: string }
/** An upload waiting on the check card: one file (.zip / SKILL.md), a folder's files, or a dropped path (Rust keeps it). */
export type Upload = { kind: "file"; file: File } | { kind: "folder"; files: { path: string; file: File }[] } | { kind: "dropped" } | { kind: "made"; text: string };
/** ok: the skill's name; err: a short code from Rust ("exists:crane-quotation", "bad:no_name", …). */
export type SkillResult = { ok: string } | { err: string };

const bodyOf = (md: string) => md.replace(/\r\n/g, "\n").replace(/^---\n[\s\S]*?\n---\n/, "");
const headOf = (md: string, key: string) => (md.match(new RegExp(`^${key}:\\s*(.*)$`, "m"))?.[1] ?? "").trim();

// Example skills for the preview only (the sample set Ali picked from, mockups/skills_options.html)
const ex = (name: string, description: string, steps: string) => `---\nname: ${name}\ndescription: ${description}\n---\n${steps}\n`;
const EXAMPLES: [SkillRow, string][] = [
  [{ name: "crane-quotation", description: "Write a crane rental quotation in EGP with VAT 14 % on the company template; code checks every sum.", built_in: false, on: true, files: ["Price list.xlsx", "template.docx"], has_scripts: false, group: "work", source: "chat", size: 0, programs: [] },
    "1. Ask for the client, crane, days, site and transport.\n2. Fill template.docx. Prices from Price list.xlsx.\n3. Money by the calc tool (VAT 14 %), never by hand.\n4. Show the quote before saving or sending."],
  [{ name: "load-chart-check", description: "Read a crane's load chart (PDF) and check a lift: radius, boom length, load with rigging, and the margin left.", built_in: false, on: true, files: ["charts/README.md"], has_scripts: false, group: "work", source: "zip", size: 0, programs: [] },
    "1. Find the chart for the crane and counterweight.\n2. Read the capacity at the radius and boom length.\n3. Load + rigging must stay under 75 % of it."],
  [{ name: "rfq-reply", description: "Answer an RFQ email: pull out the crane, tons, site and dates, then draft the reply for you to check.", built_in: false, on: true, files: [], has_scripts: false, group: "work", source: "chat", size: 0, programs: [] },
    "1. Pull out crane, tons, site, dates.\n2. Draft the reply; never send it."],
  [{ name: "pdf-fill-forms", description: "Fill a PDF form (customs, site permits) from your data, then show it to you before saving.", built_in: false, on: true, files: ["fill.py"], has_scripts: true, group: "papers", source: "file", size: 0, programs: ["fill.py"] },
    "1. Read the form's fields.\n2. Run fill.py in the code box (asks first).\n3. Show the filled form before saving."],
  [{ name: "site-photo-report", description: "Turn site photos into a short report with captions, the date and the crane in each photo.", built_in: false, on: true, files: [], has_scripts: false, group: "papers", source: "chat", size: 0, programs: [] },
    "1. One caption per photo.\n2. Date and crane under each."],
  [{ name: "turkish-practice", description: "Turkish practice: 10 phrases a day, a short quiz, explained in Egyptian Arabic.", built_in: false, on: false, files: ["phrases.md"], has_scripts: false, group: "learning", source: "file", size: 0, programs: [] },
    "1. 10 phrases.\n2. A 5-question quiz."],
  [{ name: "frontend-design", description: "Create distinctive, production-grade frontend interfaces with high design quality.", built_in: false, on: false, files: ["LICENSE.txt"], has_scripts: false, group: "other", source: "library:anthropic", size: 0, programs: [] },
    "1. Pick a clear visual direction before writing code.\n2. Avoid generic AI-looking layouts."],
];
let preview: { row: SkillRow; md: string }[] = [
  { row: { name: "skill-creator", description: headOf(creatorMd, "description"), built_in: true, on: true, files: [], has_scripts: false, group: "other", source: "built_in", size: creatorMd.length, programs: [] }, md: creatorMd },
  ...EXAMPLES.map(([row, steps]) => { const md = ex(row.name, row.description, steps); return { row: { ...row, size: new TextEncoder().encode(md).length }, md }; }),
];
const PREVIEW_USES: Record<string, SkillUse[]> = {
  "crane-quotation": [
    ["Today 10:42", "Quote for Delta Steel Co.: 50 t crane, 6 days"], ["Today 09:15", "Quote for Nile Build: 100 t crawler"],
    ["Tue 8 Dec", "Re-do quote Q-2026-0143 with transport"], ["Mon 7 Dec", "Quote in EGP for Port Said site"], ["Sun 6 Dec", "Two cranes, one quote"],
  ].map(([title, question], i) => ({ chat: "preview-" + i, title, updated_ms: Date.UTC(2026, 11, 9 - i, 10), turn: 0, question })),
};

export async function listSkills(): Promise<SkillRow[]> {
  if (inTauri()) return invoke<SkillRow[]>("skills_list");
  return preview.map((p) => ({ ...p.row }));
}
/** SK-U5 File tab: the whole SKILL.md as written (header too). */
export async function skillText(name: string): Promise<string> {
  if (inTauri()) return invoke<string>("skills_text", { name });
  return preview.find((p) => p.row.name === name)?.md ?? "";
}
/** SK-U5: move a skill to another group. */
export async function setSkillGroup(name: string, group: string): Promise<void> {
  if (inTauri()) return invoke("skills_set_group", { name, group });
  preview = preview.map((p) => (p.row.name === name ? { ...p, row: { ...p.row, group } } : p));
}
/** SK-U5 "Used in": the questions whose answer read this skill (from the saved chats). */
export async function skillUsedIn(name: string): Promise<SkillUse[]> {
  if (inTauri()) return invoke<SkillUse[]>("skills_used_in", { name });
  return PREVIEW_USES[name] ?? [];
}
/** SK-U3 "Not this skill": the next question is answered without these skills (that question only). */
export async function skipSkillsOnce(names: string[]): Promise<void> {
  if (inTauri()) return invoke("skills_skip_once", { names });
  previewSkip = names;
}
let previewSkip: string[] = [];
/** Preview only: the skills to leave out of this question (taken once, like Rust's start_turn). */
export function previewTakeSkip(): string[] { const s = previewSkip; previewSkip = []; return s; }
/** SK-U6 "Drop here": while the Skills screen is open, drops come to it (true), not to the chat. */
export async function skillsDropHere(on: boolean): Promise<void> {
  if (inTauri()) return invoke("skills_drop_here", { on });
}
/** SK-U6: a file or folder dropped on the Skills screen, checked by Rust ({check} or {err}). */
export async function onSkillDrop(cb: (r: { check: SkillCheck } | { err: string }) => void): Promise<() => void> {
  if (!inTauri()) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  return listen<{ check: SkillCheck } | { err: string }>("skills_drop", (e) => cb(e.payload));
}
export async function readSkill(name: string): Promise<string> {
  if (inTauri()) return invoke<string>("skills_read", { name });
  return bodyOf(preview.find((p) => p.row.name === name)?.md ?? "");
}
export async function setSkillOn(name: string, on: boolean): Promise<void> {
  if (inTauri()) return invoke("skills_set_on", { name, on });
  preview = preview.map((p) => (p.row.name === name ? { ...p, row: { ...p.row, on } } : p));
}
/** Moves it to the skills trash (the screen asks first). */
export async function removeSkill(name: string): Promise<void> {
  if (inTauri()) return invoke("skills_remove", { name });
  preview = preview.filter((p) => p.row.name !== name);
}

/** The same checks Rust makes, only for the preview (the app itself always asks Rust). */
function previewCheck(md: string, files: string[] = [], total = 0): { check: SkillCheck } | { err: string } {
  const t = md.replace(/^\uFEFF/, "");
  const bytes = new TextEncoder().encode(md).length;
  if (bytes > 256 * 1024) return { err: "bad:too_big" };
  if (!t.replace(/\r\n/g, "\n").startsWith("---\n")) return { err: "bad:no_header" };
  const name = headOf(t, "name");
  if (!name) return { err: "bad:no_name" };
  if (!/^[a-z0-9]+(-[a-z0-9]+)*$/.test(name) || name.length > 64) return { err: "bad:bad_name" };
  const description = headOf(t, "description");
  if (!description) return { err: "bad:no_description" };
  if ([...description].length > 1024) return { err: "bad:description_long" };
  return { check: { name, description, desc_chars: [...description].length, md_bytes: bytes, total_bytes: total || bytes, files, programs: files.filter((f) => /\.(py|js|mjs|ts|sh|bash|ps1|bat|cmd|exe|dll|vbs|rb|pl)$/i.test(f)), exists: preview.some((p) => p.row.name === name), text: md, claude_fix: /^description: [^"'>|].*(: | #)/m.test(t) } };
}

function previewAdd(md: string, replace: boolean, source = "file", files: string[] = []): SkillResult {
  const t = md.replace(/^﻿/, "");
  if (!t.replace(/\r\n/g, "\n").startsWith("---\n")) return { err: "bad:no_header" };
  const name = headOf(t, "name");
  if (!name) return { err: "bad:no_name" };
  if (!/^[a-z0-9]+(-[a-z0-9]+)*$/.test(name) || name.length > 64) return { err: "bad:bad_name" };
  const description = headOf(t, "description");
  if (!description) return { err: "bad:no_description" };
  const old = preview.find((p) => p.row.name === name);
  if (old?.row.built_in) return { err: "built_in:" + name };
  if (old && !replace) return { err: "exists:" + name };
  const programs = files.filter((f) => /\.(py|js|mjs|ts|sh|bash|ps1|bat|cmd|exe|dll|vbs|rb|pl)$/i.test(f));
  preview = [...preview.filter((p) => p.row.name !== name), { row: { name, description, built_in: false, on: true, files, has_scripts: programs.length > 0, group: "work", source, size: new TextEncoder().encode(t).length, programs }, md: t }];
  return { ok: name };
}

const asResult = (p: Promise<string>): Promise<SkillResult> => p.then((ok) => ({ ok }), (e) => ({ err: String(e) }));

/** Upload (K-U1): a .zip made in Claude, or a SKILL.md. `replace` only after Ali said yes. */
export async function importSkill(file: File, replace = false): Promise<SkillResult> {
  const bytes = new Uint8Array(await file.arrayBuffer());
  if (inTauri()) return asResult(invoke<string>("skills_import", { fileName: file.name, bytes: Array.from(bytes), replace }));
  if (file.name.toLowerCase().endsWith(".zip")) return { err: "preview_zip" };
  return previewAdd(new TextDecoder().decode(bytes), replace);
}
/** "Save to my skills" under the skill creator's answer (K-U3). */
export async function saveMadeSkill(text: string, replace = false): Promise<SkillResult> {
  if (inTauri()) return asResult(invoke<string>("skills_save_made", { text, replace }));
  return previewAdd(text, replace, "chat");
}

const bytesOf = async (f: File) => Array.from(new Uint8Array(await f.arrayBuffer()));
/** A folder's files as Rust takes them: the path inside the picked folder (with the folder's own name first). */
const folderFiles = async (files: { path: string; file: File }[]) => Promise.all(files.map(async (x) => [x.path, await bytesOf(x.file)] as [string, number[]]));
const pathIn = (f: { path: string }) => f.path.split("/").slice(1).join("/");

/** SK-U6: every way in ends at the same check card (nothing is saved yet). */
export async function checkSkill(u: Upload): Promise<{ check: SkillCheck } | { err: string }> {
  if (inTauri()) {
    const call = u.kind === "made" ? invoke<SkillCheck>("skills_check_made", { text: u.text })
      : u.kind === "folder" ? invoke<SkillCheck>("skills_check", { fileName: "", bytes: [], files: await folderFiles(u.files) })
      : u.kind === "file" ? invoke<SkillCheck>("skills_check", { fileName: u.file.name, bytes: await bytesOf(u.file), files: null })
      : Promise.reject("not_found");
    return call.then((check) => ({ check }), (e) => ({ err: String(e) }));
  }
  if (u.kind === "made") return previewCheck(u.text);
  if (u.kind === "file") {
    if (u.file.name.toLowerCase().endsWith(".zip")) return { err: "preview_zip" };
    return previewCheck(new TextDecoder().decode(await u.file.arrayBuffer()));
  }
  if (u.kind === "folder") {
    const top = u.files.find((f) => pathIn(f) === "SKILL.md");
    if (!top) return { err: "no_skill_file" };
    const rest = u.files.filter((f) => f !== top).map(pathIn).sort();
    const total = u.files.reduce((a, f) => a + f.file.size, 0);
    return previewCheck(new TextDecoder().decode(await top.file.arrayBuffer()), rest, total);
  }
  return { err: "not_found" };
}
/** SK-U6 "Add skill" on the check card: the same upload, checked again by Rust and saved. */
export async function addSkill(u: Upload, replace = false): Promise<SkillResult> {
  if (u.kind === "file") return importSkill(u.file, replace);
  if (u.kind === "made") return saveMadeSkill(u.text, replace);
  if (inTauri()) {
    if (u.kind === "dropped") return asResult(invoke<string>("skills_import_dropped", { replace }));
    return asResult(invoke<string>("skills_import_folder", { files: await folderFiles(u.files), replace }));
  }
  if (u.kind === "folder") {
    const top = u.files.find((f) => pathIn(f) === "SKILL.md");
    if (!top) return { err: "no_skill_file" };
    return previewAdd(new TextDecoder().decode(await top.file.arrayBuffer()), replace, "folder", u.files.filter((f) => f !== top).map(pathIn).sort());
  }
  return { err: "not_found" };
}
/** SK-U5 Export for Claude as a folder (Documents/Super App/Skills/<name>/). */
export async function exportSkillFolder(name: string): Promise<SkillResult> {
  if (inTauri()) return asResult(invoke<string>("skills_export_folder", { name }));
  return { ok: `Documents/Super App/Skills/${name}` };
}
/** Download for Claude (K-U4): returns where the .zip was saved. */
export async function exportSkill(name: string): Promise<SkillResult> {
  if (inTauri()) return asResult(invoke<string>("skills_export", { name }));
  return { ok: `Documents/Super App/Skills/${name}.zip` };
}
