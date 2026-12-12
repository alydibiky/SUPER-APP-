// Settings → Sites (Ali's LC1, OK 2026-12-09): the sites the agent may use. Ali signs in himself in the app's own
// browser window; a password is saved only when he asks, kept by Windows, typed by the app's code on that site only.
// In the browser preview (no laptop app) it shows the sample from the combined page and the buttons work on it.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface Site {
  id: string; host: string; url: string; name: string; added_ms: number; signed_in_ms: number | null; password_ms: number | null;
  watch: number | null; last_check_ms: number; last_status: string;
}
export interface SitesView { sites: Site[]; passwords_kept_by: "windows" | "memory" }

const d = (m: number, day: number) => Date.UTC(2026, m, day, 7, 0);
const sample = (): SitesView => ({
  passwords_kept_by: "windows",
  sites: [
    { id: "s1", host: "tenders.example.gov.eg", url: "https://tenders.example.gov.eg/", name: "Tenders site", added_ms: d(10, 30), signed_in_ms: d(10, 30), password_ms: null, watch: null, last_check_ms: 0, last_status: "" },
    { id: "s2", host: "parts.example.com", url: "https://parts.example.com/orders", name: "Spare-parts supplier portal", added_ms: d(11, 9), signed_in_ms: d(11, 9), password_ms: d(11, 9), watch: 540, last_check_ms: d(11, 11), last_status: "changed" },
  ],
});
let pv: SitesView | null = null;
const preview = () => (pv ??= sample());
const host = (u: string) => u.trim().replace(/^https:\/\//i, "").split(/[/?#:]/)[0].toLowerCase().replace(/\.$/, "");

export async function sitesView(): Promise<SitesView> { return inTauri() ? invoke<SitesView>("sites_view") : structuredClone(preview()); }

export async function sitesAdd(url: string, name: string, watch: number | null): Promise<SitesView> {
  if (inTauri()) return invoke<SitesView>("sites_add", { url, name, watch });
  if (/^http:\/\//i.test(url.trim())) throw new Error("not_encrypted");
  const h = host(url);
  if (!/^[a-z0-9-]+(\.[a-z0-9-]+)+$/.test(h)) throw new Error("not_a_safe_https_address");
  const v = preview();
  if (!v.sites.some((s) => s.host === h)) v.sites.push({ id: "s" + (v.sites.length + 1), host: h, url: "https://" + h + "/", name: name.trim() || h, added_ms: Date.now(), signed_in_ms: null, password_ms: null, watch, last_check_ms: 0, last_status: "" });
  return structuredClone(v);
}

const local = (id: string, f: (s: Site) => void): SitesView => { const v = preview(); const s = v.sites.find((x) => x.id === id); if (!s) throw new Error("not_found"); f(s); return structuredClone(v); };

export async function sitesWatch(id: string, watch: number | null): Promise<SitesView> {
  return inTauri() ? invoke<SitesView>("sites_watch", { id, watch }) : local(id, (s) => { s.watch = watch; });
}
export async function sitesRemove(id: string): Promise<SitesView> {
  if (inTauri()) return invoke<SitesView>("sites_remove", { id });
  const v = preview(); v.sites = v.sites.filter((s) => s.id !== id); return structuredClone(v);
}
/** The password goes straight from Ali's box to Windows; the screen keeps no copy. */
export async function sitesSavePassword(id: string, user: string, password: string): Promise<SitesView> {
  if (!password) throw new Error("bad_password");
  return inTauri() ? invoke<SitesView>("sites_save_password", { id, user, password }) : local(id, (s) => { s.password_ms = Date.now(); });
}
export async function sitesForgetPassword(id: string): Promise<SitesView> {
  return inTauri() ? invoke<SitesView>("sites_forget_password", { id }) : local(id, (s) => { s.password_ms = null; });
}
/** Open in the app's own browser window (by id, or by a page's address from a notice). */
export async function sitesOpen(idOrUrl: string): Promise<void> {
  if (inTauri()) return invoke("sites_open", { id: idOrUrl.includes("://") ? host(idOrUrl) : idOrUrl });
}
export async function sitesFill(): Promise<void> { if (inTauri()) return invoke("sites_fill"); }
export async function sitesCheck(id: string): Promise<SitesView> {
  return inTauri() ? invoke<SitesView>("sites_check", { id }) : local(id, (s) => { s.last_check_ms = Date.now(); s.last_status = "ok"; });
}
