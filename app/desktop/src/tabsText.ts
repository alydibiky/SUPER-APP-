// TR-U5 / TR-U10 tabs (Ali's OK 2026-12-07): Summary / To do / Translate for a recording, Summary / To do /
// Decisions for a chat. The AI writes them in Rust (src-tauri/src/tabs.rs) and code checks every [time]; this side
// shows them: each point with its [time] as a ▶ chip (a recording) or a time chip (a chat), ⚠ points in coral.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export type TabKind = "summary" | "todo" | "decisions" | "translate";
export interface Tab { text: string; unchecked: number; source_hash: string }

/** Why code could not confirm a point (Rust tabs::mark): its time, a number, or a translated line. */
export type Why = "" | "time" | "number" | "untranslated" | "numbers";
/** One shown point: its words, the times it cites, whether code could not confirm it, why, and (a translated line
 *  whose numbers differ) the original's words. */
export interface Point { words: string; times: string[]; warn: boolean; why: Why; original: string }

function whyOf(flag: string): Why {
  if (!flag) return "";
  if (flag.startsWith("number not in")) return "number";
  if (flag.startsWith("numbers differ")) return "numbers";
  if (flag.startsWith("not translated")) return "untranslated";
  return "time";
}

/** Same rule as Rust tabs::cited: [0:13], [1:02:05] or a chat's [2026-12-07 10:02]. */
export function cites(s: string): string[] {
  const out: string[] = [];
  for (const m of s.matchAll(/\[([0-9: -]+)\]/g)) if (m[1].includes(":") && m[1].trim()) out.push(m[1].trim());
  return out;
}

/** A tab's text → points (a list) or lines (a translation). The ⚠ mark and the times come out of the words. */
export function points(text: string): Point[] {
  return (text ?? "").split("\n").map((l) => l.trim()).filter((l) => l && l !== "- none").map((l) => {
    const k = l.indexOf("⚠");
    const warn = k >= 0;
    const flag = warn ? l.slice(k + 1).trim() : "";
    const why = whyOf(flag);
    const original = why === "numbers" ? flag.replace(/^numbers differ from the original:\s*/, "") : "";
    const times = cites(warn ? l.slice(0, k) : l);
    const words = (warn ? l.slice(0, k) : l).replace(/^- /, "").replace(/\s*\[[0-9: -]+\]/g, "").trim();
    return { words, times, warn, why, original };
  });
}

/** "0:13" → seconds (for ▶ at that moment); NaN for a chat's date-time. */
export function secondsOf(at: string): number {
  if (!/^\d+(:\d{1,2}){1,2}$/.test(at)) return NaN;
  return at.split(":").reduce((a, x) => a * 60 + Number(x), 0);
}

/** Recordings: Text | Summary | To do | Translate. Chats: Chat with text | Summary | To do | Decisions. */
export const RECORDING_TABS: TabKind[] = ["summary", "todo", "translate"];
export const CHAT_TABS: TabKind[] = ["summary", "todo", "decisions"];

/** The error code from writing a tab → its message key. */
export function tabErr(code: string): "tab.err.busy" | "tab.err.no_model" | "tab.err.other" {
  if (code === "busy") return "tab.err.busy";
  if (code === "not_ready" || code === "no_model" || code === "no_answer" || code.startsWith("engine")) return "tab.err.no_model";
  return "tab.err.other";
}

export async function trTab(id: string, kind: TabKind, again = false): Promise<Tab> {
  if (inTauri()) return invoke<Tab>("transcriber_tab", { id, kind, again });
  await new Promise((r) => setTimeout(r, 150));
  const t = PREVIEW_REC[kind];
  if (!t) throw "empty";
  return { text: t, unchecked: (t.match(/⚠/g) ?? []).length, source_hash: "p" };
}
export async function chatxTab(id: string, kind: TabKind, again = false): Promise<Tab> {
  if (inTauri()) return invoke<Tab>("chatx_tab", { id, kind, again });
  await new Promise((r) => setTimeout(r, 150));
  const t = PREVIEW_CHAT[kind];
  if (!t) throw "empty";
  return { text: t, unchecked: 0, source_hash: "p" };
}

// ---------- preview (browser only): Ali's examples; every [time] is a real line of the example ----------
const PREVIEW_REC: Partial<Record<TabKind, string>> = {
  summary: "- الونش الـ 100 طن وصل الموقع الساعة 7 الصبح [0:00]\n- الأرض طرية عند الركن الشمالي ومحتاجين ألواح خشب تحت الرجول [0:06]\n- المهندس طلب ألواح 1.2 × 1.2 متر ومفيش رفع قبل ما يشوف الصور [0:13]\n- هاني هيبعت الصور خلال 10 دقايق [0:21]",
  todo: "- حط ألواح خشب 1.2 × 1.2 متر تحت الرجول — Hany [0:13]\n- ابعت صور الأرض قبل الرفع — Hany [0:21]\n- جهز الونش الـ 220 طن — Hany [0:00] ⚠ number not in that line",
  translate: "[0:00] Hany: Engineer, the 100 t crane reached the site at 7 in the morning\n[0:06] Hany: The ground is soft at the north corner; we need wooden pads under the outriggers\n[0:13] Speaker 2: OK, use the 1.2 × 1.2 m pads and don't start lifting until I see the photos\n[0:21] Hany: OK, I'll send the photos in 10 minutes",
};
const PREVIEW_CHAT: Partial<Record<TabKind, string>> = {
  summary: "- هاني سأل لو الونش وصل [2026-12-07 10:02]\n- علي قال إن الونش وصل ويبدأوا يفردوا الرجول بعد الألواح [2026-12-07 10:03]\n- الألواح في العربية التانية وتوصل خلال عشر دقايق [2026-12-07 10:05]\n- محمد قال إن الونش الـ 100 طن رجع الساحة [2026-12-08 08:15]",
  todo: "- حط الألواح قبل فرد الرجول — Hany [2026-12-07 10:03]\n- ابعت الصور خلال عشر دقايق — Hany [2026-12-07 10:20]",
  decisions: "- مفيش فرد للرجول غير بعد ما الألواح تتحط [2026-12-07 10:03]",
};
