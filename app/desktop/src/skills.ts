// Talks to the Rust skills store (src-tauri/src/skills_store.rs, K-U1–U5). Outside the app (browser
// previews and screenshots) a clearly labelled preview list is used: the real built-in skill creator
// plus one example skill.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";
import creatorMd from "../src-tauri/skills/skill-creator/SKILL.md?raw";

export interface SkillRow { name: string; description: string; built_in: boolean; on: boolean; files: string[]; has_scripts: boolean }
/** ok: the skill's name; err: a short code from Rust ("exists:crane-quotation", "bad:no_name", …). */
export type SkillResult = { ok: string } | { err: string };

const bodyOf = (md: string) => md.replace(/\r\n/g, "\n").replace(/^---\n[\s\S]*?\n---\n/, "");
const headOf = (md: string, key: string) => (md.match(new RegExp(`^${key}:\\s*(.*)$`, "m"))?.[1] ?? "").trim();

const EXAMPLE = "---\nname: crane-quotation\ndescription: Write a crane rental quotation in KWD or EGP with the company template. Use for عرض سعر ونش.\n---\n1. Ask for the client, crane, days and site.\n2. Take the day rate from Memory; the app's calculator checks the total.\n3. Use the A&A quotation template.\n";
let preview: { row: SkillRow; md: string }[] = [
  { row: { name: "skill-creator", description: headOf(creatorMd, "description"), built_in: true, on: true, files: [], has_scripts: false }, md: creatorMd },
  { row: { name: "crane-quotation", description: headOf(EXAMPLE, "description"), built_in: false, on: true, files: ["reference/rates.md"], has_scripts: false }, md: EXAMPLE },
];

export async function listSkills(): Promise<SkillRow[]> {
  if (inTauri()) return invoke<SkillRow[]>("skills_list");
  return preview.map((p) => ({ ...p.row }));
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
function previewAdd(md: string, replace: boolean): SkillResult {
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
  preview = [...preview.filter((p) => p.row.name !== name), { row: { name, description, built_in: false, on: true, files: [], has_scripts: false }, md: t }];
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
  return previewAdd(text, replace);
}
/** Download for Claude (K-U4): returns where the .zip was saved. */
export async function exportSkill(name: string): Promise<SkillResult> {
  if (inTauri()) return asResult(invoke<string>("skills_export", { name }));
  return { ok: `Documents/Super App/Skills/${name}.zip` };
}
