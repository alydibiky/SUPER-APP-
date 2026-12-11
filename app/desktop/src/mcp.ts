// MC1 (Ali's OK 2026-12-11): outside tools through MCP ↔ the laptop (src-tauri/src/mcp_desk.rs decides: the OK,
// "reads (free)" / "asks first" from the action gate, keys in Windows Credential Manager). Outside the app a small
// stand-in plays a Notion example so the screen can be seen and tested.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export type Mode = "off" | "read_only" | "ask_for_changes";
export type May = "free" | "asks" | "never";
export interface McpAction { name: string; description: string; kind: string; may: May }
export interface McpTool { id: string; name: string; how: "stdio" | "http"; where: string; mode: Mode; ok: boolean; has_key: boolean; tools: McpAction[] }
export interface Preset { id: string; name: string; how: "stdio" | "http"; command?: string; args?: string[]; url?: string; key_env?: string; key_help: string; needs: string; licence: string }
export interface McpView { tools: McpTool[]; presets: Preset[]; stopped: boolean; node: boolean; log: { n: number; server: string; tool: string; verdict: { is: string; why?: string } }[] }
export interface Spec { name: string; how: "stdio" | "http"; command: string; args: string[]; url: string; key_env: string }

const A = (name: string, kind: string, may: May, description: string): McpAction => ({ name, kind, may, description });
const NOTION: McpTool = { id: "notion", name: "Notion", how: "stdio", where: "npx -y @notionhq/notion-mcp-server@2.6.1", mode: "off", ok: false, has_key: true, tools: [
  A("API-post-search", "send", "asks", "Search pages and databases by title"),
  A("API-get-block-children", "read", "free", "Read a page's content"),
  A("API-retrieve-a-page", "unknown", "asks", "Get a page's properties"),
  A("API-query-data-source", "read", "free", "List rows of a database"),
  A("API-patch-page", "write", "asks", "Change a page's properties"),
  A("API-post-page", "send", "asks", "Make a new page"),
  A("API-delete-a-block", "delete", "asks", "Delete a block"),
] };
let pv: McpView = { tools: [], presets: [
  { id: "notion", name: "Notion", how: "stdio", command: "npx", args: ["-y", "@notionhq/notion-mcp-server@2.6.1"], key_env: "NOTION_TOKEN", key_help: "Notion → Settings → Connections → Develop or manage integrations → New integration → copy the Internal Integration Secret. Then share the pages it may see with that integration.", needs: "node", licence: "MIT" },
  { id: "github", name: "GitHub", how: "http", url: "https://api.githubcopilot.com/mcp/", key_help: "GitHub → Settings → Developer settings → Personal access tokens → Fine-grained → only the repositories you want, read access.", needs: "", licence: "MIT" },
  { id: "custom", name: "Other tool", how: "stdio", command: "", args: [], key_env: "", key_help: "", needs: "", licence: "" },
], stopped: false, node: true, log: [] };
/** For screenshots: start with Notion added (and OK'd or not). */
export function resetMcpPreview(withNotion: false | Mode = false) { pv = { ...pv, tools: withNotion ? [{ ...NOTION, mode: withNotion, ok: withNotion !== "off" }] : [] }; }

export async function mcpView(): Promise<McpView> { return inTauri() ? invoke<McpView>("mcp_view") : structuredClone(pv); }
export async function mcpAdd(spec: Spec, key: string | null): Promise<McpTool> {
  if (inTauri()) { await invoke("mcp_add", { spec, key }); return (await mcpView()).tools.find((t) => t.name === spec.name) ?? (await mcpView()).tools.slice(-1)[0]; }
  if (!spec.name.trim()) throw "bad_name";
  const t = { ...NOTION, name: spec.name, id: spec.name.toLowerCase().replace(/[^a-z0-9]+/g, "-"), has_key: !!key };
  pv = { ...pv, tools: [...pv.tools, t] };
  return t;
}
export async function mcpMode(id: string, mode: Mode): Promise<void> {
  if (inTauri()) return invoke("mcp_mode", { id, mode });
  pv = { ...pv, tools: pv.tools.map((t) => t.id === id ? { ...t, mode, ok: t.ok || mode !== "off" } : t) };
}
export async function mcpRefresh(id: string): Promise<void> { if (inTauri()) await invoke("mcp_refresh", { id }); }
export async function mcpRemove(id: string): Promise<void> {
  if (inTauri()) return invoke("mcp_remove", { id });
  pv = { ...pv, tools: pv.tools.filter((t) => t.id !== id) };
}
export async function mcpStop(on: boolean): Promise<void> { if (inTauri()) return invoke("mcp_stop", { on }); pv = { ...pv, stopped: on }; }

/** "a b 'c d'" → ["a","b","c d"] (the Other tool's command line). */
export function splitArgs(s: string): string[] {
  const out: string[] = []; let cur = ""; let q: string | null = null; let any = false;
  for (const c of s) {
    if (q) { if (c === q) q = null; else cur += c; continue; }
    if (c === '"' || c === "'") { q = c; any = true; continue; }
    if (/\s/.test(c)) { if (cur || any) out.push(cur); cur = ""; any = false; continue; }
    cur += c;
  }
  if (cur || any) out.push(cur);
  return out;
}
/** Why a typed key would be unsafe where it is (in the command or address: it'd be saved as plain text). */
export const looksLikeKey = (s: string) => /(ghp_|github_pat_|secret_|ntn_|sk-|xoxb-|token=)/i.test(s) || s.split(/[^A-Za-z0-9_-]+/).some((w) => w.length >= 32 && /\d/.test(w) && /[A-Za-z]/.test(w) && !w.includes("-"));
