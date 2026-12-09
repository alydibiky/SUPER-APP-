// Connections (Ali's OK U1–U9, 2026-12-09; page mockups/connect_combined.html). Rust (src-tauri/src/connections.rs)
// decides every rule: reading only first, sending its own switch, every send asks. This file only talks to it.
// Outside the app (preview, tests) it shows the page's example: Excel/OneDrive and Gmail reading only.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export type ConnState = "off" | "reading" | "sending";
export interface ConnApp { id: string; code: string; name: string; provider: string; helper: string; version: string; licence: string; reads: boolean; read: string[]; send: string[]; drafts: boolean; files: boolean }
export interface ConnRow { app: ConnApp; state: ConnState; scopes: string[]; today: { read: number; sent: string[] } }
export interface ConnView { rows: ConnRow[]; ready: string[] }

const A = (id: string, code: string, name: string, provider: string, helper: string, version: string, reads: boolean, read: string[], send: string[], drafts = false, files = false): ConnApp =>
  ({ id, code, name, provider, helper, version, licence: "MIT", reads, read, send, drafts, files });
export const APPS: ConnApp[] = [
  A("onedrive", "AP1", "Excel and files on OneDrive", "Microsoft", "ms-365-mcp-server", "0.202.0", true, ["Files.Read"], ["Files.ReadWrite"], false, true),
  A("gmail", "AP2", "Gmail", "Google", "workspace-mcp", "2.10.0", true, ["gmail.readonly"], ["gmail.send"], true),
  A("outlook", "AP3", "Outlook mail", "Microsoft", "ms-365-mcp-server", "0.202.0", true, ["Mail.Read", "Calendars.Read"], ["Mail.Send"]),
  A("drive", "AP4", "Google Drive", "Google", "workspace-mcp", "2.10.0", true, ["drive.readonly"], ["drive.file"], false, true),
  A("whatsapp", "AP5", "WhatsApp Business", "Meta", "own connector (Meta Cloud API)", "", false, [], ["whatsapp_business_messaging"]),
];

/** The permissions asked in a state; the same rule as Rust's `Connections::scopes` (checked by a test). */
export const scopes = (a: ConnApp, st: ConnState): string[] => st === "off" ? [] : st === "reading" ? [...a.read] : [...a.read, ...a.send];

const empty = typeof location !== "undefined" && new URLSearchParams(location.search).get("conn") === "empty";
const preview: Record<string, { st: ConnState; read: number }> = empty ? {} : { onedrive: { st: "reading", read: 1 }, gmail: { st: "reading", read: 14 } };
const previewView = (): ConnView => ({
  rows: APPS.map((a) => { const p = preview[a.id]; const st = p?.st ?? "off"; return { app: a, state: st, scopes: scopes(a, st), today: { read: p?.read ?? 0, sent: [] } }; }),
  ready: [],
});

export async function connView(today: string): Promise<ConnView> {
  if (inTauri()) return invoke<ConnView>("connections_view", { today });
  return previewView();
}
export async function connSending(app: string, on: boolean, today: string): Promise<ConnView> {
  if (inTauri()) return invoke<ConnView>("connections_sending", { app, on, today });
  if (!preview[app]) throw "not_connected";
  preview[app].st = on ? "sending" : "reading";
  return previewView();
}
export async function connDisconnect(app: string, today: string): Promise<ConnView> {
  if (inTauri()) return invoke<ConnView>("connections_disconnect", { app, today });
  delete preview[app];
  return previewView();
}

/** The table's cells (CN2): a right the app doesn't have is "—"; sending is never "by itself". */
export type Cell = "—" | "on" | "off" | "asks";
export function cells(r: ConnRow): { read: Cell; drafts: Cell; send: Cell; files: Cell } {
  const on = r.state !== "off";
  const sending = r.state === "sending";
  return {
    read: on && r.app.reads ? "on" : "—",
    drafts: on && r.app.drafts ? "on" : "—",
    send: !on ? "—" : sending ? "asks" : "off",
    files: !on || !r.app.files ? "—" : sending ? "asks" : "off",
  };
}
