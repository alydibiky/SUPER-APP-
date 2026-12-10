// Gmail's one-time guide and sign-in (Ali's GG2, OK 2026-12-10; GG-U1…U6, page mockups/phone_gmail_combined.html).
// Rust (src-tauri/src/gmail_desk.rs + google.rs) checks every exact thing: the pasted keys, which pages may open,
// Google's answer, the permissions. This file only talks to it; outside the app it plays the guide for the preview.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";
import { previewConnected } from "./connections";

export const STEPS = 6;
export interface GmailView { steps: boolean[]; client_saved: boolean; state: "off" | "reading" | "sending"; pages: string[] }

// the preview matches Connections' example: Gmail already reading (keys saved), unless the page is opened with ?conn=empty
const connected = !(typeof location !== "undefined" && new URLSearchParams(location.search).get("conn") === "empty");
let pv: GmailView = connected ? { steps: [true, true, true, true, true, true], client_saved: true, state: "reading", pages: [] }
  : { steps: [false, false, false, false, false, false], client_saved: false, state: "off", pages: [] };
export function resetGmailPreview() { pv = { steps: [false, false, false, false, false, false], client_saved: false, state: "off", pages: [] }; }

export async function gmailView(): Promise<GmailView> {
  if (inTauri()) return invoke<GmailView>("gmail_view");
  return { ...pv, steps: [...pv.steps] };
}
export async function gmailTick(step: number, done: boolean): Promise<void> {
  if (inTauri()) return invoke("gmail_tick", { step, done });
  pv.steps[step] = done;
}
export async function gmailOpen(url: string): Promise<void> {
  if (inTauri()) return invoke("gmail_open", { url });
}
/** The same check Rust makes (gmail_desk::check_client), so the box says what's wrong before saving. */
export function clientProblem(id: string, secret: string): "" | "client_id_looks_wrong" | "secret_looks_wrong" {
  const i = id.trim(), s = secret.trim();
  if (!i.endsWith(".apps.googleusercontent.com") || i.length > 200 || !/^[A-Za-z0-9._-]+$/.test(i)) return "client_id_looks_wrong";
  if (!s || s.length > 100 || !/^[\x21-\x7e]+$/.test(s)) return "secret_looks_wrong";
  return "";
}
export async function gmailSaveClient(id: string, secret: string): Promise<void> {
  if (inTauri()) return invoke("gmail_save_client", { id, secret });
  const p = clientProblem(id, secret);
  if (p) throw p;
  pv.client_saved = true;
  pv.steps[5] = true;
}
/** Google's sign-in in the browser; resolves when Ali has allowed it (reading, or reading + sending). */
export async function gmailConnect(sending: boolean): Promise<string> {
  if (inTauri()) return invoke<string>("gmail_connect", { sending });
  if (!pv.client_saved) throw "gmail_client_missing";
  await new Promise((r) => setTimeout(r, 400));
  pv.state = sending ? "sending" : "reading";
  previewConnected("gmail", pv.state);
  return pv.state;
}
/** The first step not ticked yet (the one the guide opens on). */
export const currentStep = (v: GmailView) => { const i = v.steps.findIndex((d) => !d); return i < 0 ? STEPS - 1 : i; };
