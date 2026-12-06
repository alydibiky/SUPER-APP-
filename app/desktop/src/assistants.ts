// Talks to the Rust assistants store (src-tauri/src/assistants_store.rs, DS2 / DS2a–c). Outside the app
// (browser previews and screenshots) a clearly labelled preview list is used: Ali's two examples from
// the approved mock-up (Crane quotes · Gulf clients, Fleet decks) and his company's brand kit.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface Assistant { id: string; name: string; theme: string; answers: string; used_when: string[]; on: boolean; uses: number; created_ms: number }
export interface Brand { name: string; name_ar: string; contact: string; colors: { bg: string; ink: string; accent: string; second: string }; head_font: string; body_font: string; logo: string }
/** ok: the id (or nothing); err: a short code from Rust ("name_empty", "theme", "secret:password", …). */
export type AsstResult = { ok: string } | { err: string };

export const THEMES = ["nile", "steel", "blueprint", "desert", "plain", "brand"] as const;
/** The looks' colours [bg, accent, ink], for the swatches on the screen; a test keeps them the same as design.py THEMES. */
export const THEME_COLORS: Record<string, [string, string, string]> = {
  nile: ["#0B2A2E", "#E9B949", "#F3EFE4"], steel: ["#F2F1EC", "#F5C400", "#16181A"], blueprint: ["#0F3563", "#FFD166", "#EAF2FF"],
  desert: ["#F3E6CF", "#B5532A", "#2B1A10"], plain: ["#FFFFFF", "#0B5D63", "#14161A"],
};
export const HEAD_FONTS = ["Segoe UI Semibold", "Bahnschrift SemiBold", "Georgia", "Cambria", "Segoe UI Black", "Sitka Heading"];
export const BODY_FONTS = ["Segoe UI", "Calibri", "Cambria"];

let preview: Assistant[] = [
  { id: "a1", name: "Crane quotes · Gulf clients", theme: "nile", answers: "Formal Arabic, KWD with 3 decimals, always asks the days and transport", used_when: ["quote", "عرض سعر", "Kuwait", "Al-Sayer"], on: true, uses: 4, created_ms: 0 },
  { id: "a2", name: "Fleet decks", theme: "steel", answers: "English, short, one chart per brand", used_when: ["fleet", "PowerPoint", "deck", "عرض شرائح"], on: true, uses: 1, created_ms: 0 },
];
let previewTrash: Assistant[] = [];
let previewBrand: Brand = { name: "Adrighem and Aldibiki", name_ar: "أدريجم والدبيكي", contact: "", colors: { bg: "", ink: "", accent: "", second: "" }, head_font: "", body_font: "", logo: "" };

const asResult = (p: Promise<string | null | void>): Promise<AsstResult> => p.then((v) => ({ ok: v ?? "" }), (e) => ({ err: String(e) }));

/** The same first checks Rust makes, only for the preview (the app itself always asks Rust). */
function previewCheck(a: Assistant): string | null {
  if (!a.name.trim()) return "name_empty";
  if (preview.some((x) => x.id !== a.id && x.name.trim().toLowerCase().replace(/\s+/g, " ") === a.name.trim().toLowerCase().replace(/\s+/g, " "))) return "exists";
  if (a.name.trim().length > 60) return "name_long";
  if (!(THEMES as readonly string[]).includes(a.theme)) return "theme";
  if (!a.used_when.some((w) => w.trim())) return "words_empty";
  return null;
}

export async function listAssistants(): Promise<Assistant[]> {
  if (inTauri()) return invoke<Assistant[]>("assistants_list");
  return preview.map((a) => ({ ...a }));
}
export async function addAssistant(a: Assistant): Promise<AsstResult> {
  if (inTauri()) return asResult(invoke<string>("assistant_add", { a }));
  const bad = previewCheck(a);
  if (bad) return { err: bad };
  const id = "a" + (preview.length + previewTrash.length + 1);
  preview = [...preview, { ...a, id, on: true, uses: 0, used_when: a.used_when.map((w) => w.trim()).filter(Boolean) }];
  return { ok: id };
}
export async function updateAssistant(a: Assistant): Promise<AsstResult> {
  if (inTauri()) return asResult(invoke("assistant_update", { a }));
  const bad = previewCheck(a);
  if (bad) return { err: bad };
  preview = preview.map((x) => (x.id === a.id ? { ...a, uses: x.uses, used_when: a.used_when.map((w) => w.trim()).filter(Boolean) } : x));
  return { ok: a.id };
}
export async function setAssistantOn(id: string, on: boolean): Promise<void> {
  if (inTauri()) return invoke("assistant_set_on", { id, on });
  preview = preview.map((x) => (x.id === id ? { ...x, on } : x));
}
/** To the assistants' trash (the screen asks first); `restoreAssistant` puts it back (Undo). */
export async function deleteAssistant(id: string): Promise<void> {
  if (inTauri()) return invoke("assistant_delete", { id });
  previewTrash = [...previewTrash, ...preview.filter((x) => x.id === id)];
  preview = preview.filter((x) => x.id !== id);
}
export async function restoreAssistant(id: string): Promise<void> {
  if (inTauri()) return invoke("assistant_restore", { id });
  preview = [...preview, ...previewTrash.filter((x) => x.id === id)];
  previewTrash = previewTrash.filter((x) => x.id !== id);
}

export async function getBrand(): Promise<Brand> {
  if (inTauri()) return invoke<Brand>("brand_get");
  return { ...previewBrand, colors: { ...previewBrand.colors } };
}
export async function setBrand(b: Brand): Promise<{ ok: Brand } | { err: string }> {
  if (inTauri()) return invoke<Brand>("brand_set", { b }).then((ok) => ({ ok }), (e) => ({ err: String(e) }));
  const hex = (s: string) => !s.trim() || /^#?[0-9a-fA-F]{6}$/.test(s.trim());
  if (!Object.values(b.colors).every(hex)) return { err: "color" };
  previewBrand = { ...b, logo: previewBrand.logo };
  return { ok: { ...previewBrand } };
}
let previewLogo: Uint8Array | null = null;
/** A PNG or JPEG up to 5 MB (Rust checks the bytes, never the name). */
export async function setLogo(file: File): Promise<AsstResult> {
  const bytes = new Uint8Array(await file.arrayBuffer());
  if (inTauri()) return asResult(invoke<string>("brand_logo_set", { bytes: Array.from(bytes) }));
  if (bytes.length > 5 * 1024 * 1024) return { err: "logo_big" };
  const png = bytes[0] === 0x89 && bytes[1] === 0x50, jpg = bytes[0] === 0xff && bytes[1] === 0xd8;
  if (!png && !jpg) return { err: "logo_type" };
  previewLogo = bytes;
  previewBrand = { ...previewBrand, logo: png ? "logo.png" : "logo.jpg" };
  return { ok: previewBrand.logo };
}
/** The logo as a picture address for the screen ("" = none). */
export async function logoUrl(): Promise<string> {
  const bytes = inTauri() ? await invoke<number[] | null>("brand_logo_get").then((b) => (b ? new Uint8Array(b) : null)) : previewLogo;
  if (!bytes) return "";
  return URL.createObjectURL(new Blob([bytes as BlobPart]));
}
export async function removeLogo(): Promise<void> {
  if (inTauri()) return invoke("brand_logo_remove");
  previewLogo = null;
  previewBrand = { ...previewBrand, logo: "" };
}

/** DS2c "Change": this chat's assistant from the next message (null = none); auto = the app picks again. */
export async function chooseAssistant(id: string | null, auto = false): Promise<void> {
  if (inTauri()) return invoke("assistant_choose", { id, auto });
  previewChoice = auto ? undefined : id;
}
export let previewChoice: string | null | undefined;
/** DS2c: Ali's tap when two assistants fitted (null = none). */
export async function assistantAnswer(id: number, pick: string | null): Promise<void> {
  if (inTauri()) { await invoke("assistant_answer", { id, pick }); return; }
  previewAssistantAnswer?.(pick);
}
export let previewAssistantAnswer: ((pick: string | null) => void) | null = null;
export const setPreviewAssistantAnswer = (f: ((pick: string | null) => void) | null) => { previewAssistantAnswer = f; };
/** DS2b "Change" on the Save card: Ali's own fields, checked by Rust now and used when he taps Save. */
export async function editCard(a: Assistant): Promise<AsstResult> {
  if (inTauri()) return asResult(invoke("assistant_card_edit", { a }));
  const bad = previewCheck(a);
  return bad ? { err: bad } : { ok: "" };
}
