// Ali's K1 + Q1 (OK S1–S9, 2026-12-08): Ctrl+Alt+Space from any program opens a small ask box.
// Rust (src-tauri/src/shortcut.rs) decides which keys can be used and holds them; this file only talks to it,
// reads the keys Ali presses in Settings, and words the answers. Outside the app (preview, tests) it uses example data.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { inTauri } from "./engine";
import { onChat, sendChat, today, clock, type ChatEvent } from "./chat";
import { t, type Key, type Lang } from "./i18n";

/** state: free (working) · taken (another program holds the keys) · off */
export interface ShortcutView { keys: string; on: boolean; state: "free" | "taken" | "off" | string }

const preview: ShortcutView = {
  keys: "Ctrl+Alt+Space",
  on: true,
  state: typeof location !== "undefined" && new URLSearchParams(location.search).get("shortcut") === "taken" ? "taken" : "free",
};

export async function shortcutView(): Promise<ShortcutView> {
  if (inTauri()) return invoke<ShortcutView>("shortcut_view");
  return { ...preview };
}
/** "Change…". Refused with a code: empty | unknown | no_key | two_keys | no_modifier | windows_uses | apps_use | taken. */
export async function shortcutSet(keys: string): Promise<ShortcutView> {
  if (inTauri()) return invoke<ShortcutView>("shortcut_set", { keys });
  if (keys === "Ctrl+Space") throw "apps_use";
  Object.assign(preview, { keys, on: true, state: "free" });
  return { ...preview };
}
export async function shortcutOn(on: boolean): Promise<ShortcutView> {
  if (inTauri()) return invoke<ShortcutView>("shortcut_on", { on });
  Object.assign(preview, { on, state: on ? "free" : "off" });
  return { ...preview };
}
export async function shortcutRetry(): Promise<ShortcutView> {
  if (inTauri()) return invoke<ShortcutView>("shortcut_retry");
  return { ...preview };
}

const ERR: Record<string, Key> = {
  empty: "sc.err.no_key", no_key: "sc.err.no_key", unknown: "sc.err.unknown", two_keys: "sc.err.two_keys",
  no_modifier: "sc.err.no_modifier", windows_uses: "sc.err.windows_uses", apps_use: "sc.err.apps_use", taken: "sc.err.taken",
};
export const shortcutError = (lang: Lang, code: string, keys: string) => t(lang, ERR[code] ?? "sc.err.unknown", { keys });

/** The keys Ali presses while "Press the new keys…" shows, written the way Rust reads them ("Ctrl+Alt+K").
 *  null while only Ctrl / Alt / Shift / Win are down (he hasn't finished). Rust checks whether they can be used. */
export function keysFromEvent(e: { ctrlKey: boolean; altKey: boolean; shiftKey: boolean; metaKey: boolean; code: string }): string | null {
  const c = e.code;
  if (/^(Control|Alt|Shift|Meta|OS)(Left|Right)?$/.test(c) || c === "") return null;
  let key = c;
  const m = /^(?:Key([A-Z])|Digit([0-9])|Numpad([0-9]))$/.exec(c);
  if (m) key = m[1] ?? m[2] ?? m[3];
  const parts: string[] = [];
  if (e.ctrlKey) parts.push("Ctrl");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  if (e.metaKey) parts.push("Win");
  parts.push(key);
  return parts.join("+");
}

// ---- the ask box ----

/** The box's answer, word by word (only the box hears it; the main window's chat is not touched). */
export async function onAsk(cb: (e: ChatEvent) => void): Promise<() => void> {
  if (inTauri()) return listen<ChatEvent>("ask", (e) => cb(e.payload));
  return onChat(cb);
}
/** The shortcut was pressed again: the box is shown fresh. */
export async function onAskOpen(cb: () => void): Promise<() => void> {
  if (inTauri()) return listen("ask_open", () => cb());
  return () => {};
}
/** Returns the chat the question was saved in (null if nothing was asked). */
export async function askSend(text: string): Promise<string | null> {
  if (inTauri()) return invoke<string | null>("ask_send", { text, today: today(), clock: clock() });
  await sendChat(text);
  return "preview";
}
export async function askHide(): Promise<void> {
  if (inTauri()) await invoke("ask_hide");
}
export async function askOpenInApp(): Promise<void> {
  if (inTauri()) await invoke("ask_open_in_app");
}

/** The main window: "Open in the app" (a chat id) and the tray's "Shortcut settings…". */
export async function onOpenChat(cb: (id: string) => void): Promise<() => void> {
  if (inTauri()) return listen<string>("open_chat", (e) => cb(e.payload));
  return () => {};
}
export async function onOpenSettings(cb: (part: string) => void): Promise<() => void> {
  if (inTauri()) return listen<string>("open_settings", (e) => cb(e.payload));
  return () => {};
}

/** Is this window the ask box? (the app opens it as its own window labelled "ask"; ?ask in a browser preview) */
export function isAskWindow(): boolean {
  if (typeof window === "undefined") return false;
  const label = (window as unknown as { __TAURI_INTERNALS__?: { metadata?: { currentWindow?: { label?: string } } } }).__TAURI_INTERNALS__?.metadata?.currentWindow?.label;
  return label === "ask" || new URLSearchParams(location.search).has("ask");
}

/** The example on the OK'd page (S3), for previews and screenshots: Ali's crane lift, the sums worked here. */
export function exampleAsk(): { q: string; a: string } {
  const load = 12.5, hook = 0.9, rig = 0.6, chart = 17.5, radius = 18;
  const total = Math.round((load + hook + rig) * 10) / 10; // 14
  const use = Math.round((total / chart) * 100); // 80
  const f = (x: number) => x.toFixed(1);
  return {
    q: `الحمولة ${f(load)} طن والهوك بلوك ${f(hook)} والسلينجات ${f(rig)}، على ${radius} متر الجدول ${f(chart)} طن. نسبة كام؟`,
    a: `الإجمالي ${total} طن (${f(load)} + ${f(hook)} + ${f(rig)}). ${total} ÷ ${f(chart)} = ${use}٪ من الجدول.`,
  };
}
