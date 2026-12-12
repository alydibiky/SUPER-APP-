// Settings → Sites (Ali's LC1, OK 2026-12-09): which sites the agent may use, signed in by Ali himself in the app's own
// browser window; "Save my password" only when he asks (Windows keeps it; the app's code types it on that site only);
// Forget a password; and the time the assistant looks at each site every day (DU-U3, DU-U9).
import { useEffect, useState } from "react";
import { hhmm, minutes } from "./duetText";
import { t, type Key, type Lang } from "./i18n";
import { sitesAdd, sitesCheck, sitesFill, sitesForgetPassword, sitesOpen, sitesRemove, sitesSavePassword, sitesView, sitesWatch, type Site, type SitesView } from "./sites";
import { siteError, siteLine, watchLine } from "./sitesText";

export function SitesSection({ lang }: { lang: Lang }) {
  const [v, setV] = useState<SitesView | null>(null);
  const [err, setErr] = useState("");
  const [msg, setMsg] = useState("");
  const [adding, setAdding] = useState(false);
  const [form, setForm] = useState({ url: "", name: "", time: "" });
  const [pw, setPw] = useState<Site | null>(null);
  const [gone, setGone] = useState<Site | null>(null);
  useEffect(() => { void sitesView().then(setV).catch(() => {}); }, []);
  if (!v) return null;
  const run = (p: Promise<SitesView | void>, ok = "") => p.then((x) => { if (x) setV(x); setErr(""); setMsg(ok); }, (e) => { setMsg(""); setErr(siteError(lang, String(e))); });
  const add = () => {
    const w = form.time.trim() ? minutes(form.time) : null;
    if (form.time.trim() && w === null) { setErr(siteError(lang, "bad_time")); return; }
    void run(sitesAdd(form.url, form.name, w).then((x) => { setForm({ url: "", name: "", time: "" }); setAdding(false); return x; }), t(lang, "sites.added"));
  };
  const status = (s: Site) => {
    const k = s.last_status.startsWith("failed") ? "failed" : s.last_status;
    return s.last_check_ms && ["changed", "ok", "first", "signed_out", "failed"].includes(k) ? t(lang, ("sites.status." + k) as Key) : "";
  };
  return (
    <section className="card" aria-labelledby="set-sites" data-testid="set-sites">
      <h2 id="set-sites">{t(lang, "sites.title")}</h2>
      <p className="small mute">{t(lang, "sites.lead")}</p>
      {v.sites.map((s) => (
        <div key={s.id} className="siterow" data-testid={"site-" + s.id}>
          <div className="row wrap">
            <b className="grow" dir="auto">{s.name}</b>
            <span className={"chip" + (s.password_ms ? " t-ok" : "")} data-testid="site-line">{siteLine(lang, s)}</span>
          </div>
          <p className="small mute" dir="ltr">{s.host}</p>
          <div className="row small wrap">
            <span className="grow" data-testid="site-watch">{watchLine(lang, s)}{status(s) && <span className="mute"> · {status(s)}</span>}</span>
            <input key={s.id + (s.watch ?? "x")} className="time" defaultValue={s.watch == null ? "" : hhmm(s.watch)} placeholder="09:00" aria-label={t(lang, "sites.time")} size={5} inputMode="numeric"
              onBlur={(e) => { const x = e.target.value.trim(); const m = x ? minutes(x) : null; if (x && m === null) { setErr(siteError(lang, "bad_time")); return; } if (m !== s.watch) void run(sitesWatch(s.id, m)); }} data-testid="site-time" />
          </div>
          <div className="row wrap">
            <button className="gold" onClick={() => void run(sitesOpen(s.id))} data-testid="site-open">{t(lang, "sites.open")}</button>
            {s.watch != null && <button className="ghost" onClick={() => void run(sitesCheck(s.id))} data-testid="site-check">{t(lang, "sites.check")}</button>}
            {s.password_ms
              ? <><button className="ghost" onClick={() => void run(sitesFill())} data-testid="site-fill">{t(lang, "sites.fill")}</button>
                  <button className="ghost" onClick={() => void run(sitesForgetPassword(s.id))} data-testid="site-forget">{t(lang, "sites.forget")}</button></>
              : <button className="ghost" onClick={() => setPw(s)} data-testid="site-save">{t(lang, "sites.save")}</button>}
            <button className="ghost" onClick={() => setGone(s)} data-testid="site-remove">{t(lang, "sites.remove")}</button>
          </div>
          {gone?.id === s.id && (
            <div className="row wrap ask small" role="alertdialog" data-testid="site-remove-ask">
              <span className="grow">{t(lang, "sites.removeAsk", { name: s.name })}</span>
              <button className="gold" onClick={() => { setGone(null); void run(sitesRemove(s.id)); }} data-testid="site-remove-yes">{t(lang, "sites.yesRemove")}</button>
              <button className="ghost" onClick={() => setGone(null)}>{t(lang, "sites.no")}</button>
            </div>
          )}
          {pw?.id === s.id && <SavePassword lang={lang} site={s} onDone={(x) => { setPw(null); if (x) setV(x); }} onError={(e) => setErr(siteError(lang, e))} />}
        </div>
      ))}
      {adding ? (
        <div className="siterow" data-testid="site-add-form">
          <label className="small">{t(lang, "sites.addr")}<input dir="ltr" value={form.url} placeholder="https://parts.example.com/orders" onChange={(e) => setForm({ ...form, url: e.target.value })} data-testid="site-url" /></label>
          <label className="small">{t(lang, "sites.name")}<input dir="auto" value={form.name} placeholder="Supplier portal" onChange={(e) => setForm({ ...form, name: e.target.value })} data-testid="site-name" /></label>
          <label className="small">{t(lang, "sites.time")}<input className="time" value={form.time} placeholder="09:00" size={5} onChange={(e) => setForm({ ...form, time: e.target.value })} data-testid="site-addtime" /></label>
          <div className="row"><button className="gold" onClick={add} data-testid="site-add-ok">{t(lang, "sites.add")}</button><button className="ghost" onClick={() => setAdding(false)}>{t(lang, "sites.no")}</button></div>
        </div>
      ) : <div className="row"><button className="ghost" onClick={() => setAdding(true)} data-testid="site-add">{t(lang, "sites.add")}</button></div>}
      <p className="small mute" data-testid="sites-kept">{t(lang, "sites.kept")}{v.passwords_kept_by === "memory" && <> {t(lang, "sites.memory")}</>}</p>
      {msg && <p className="ok small" role="status" data-testid="sites-msg">{msg}</p>}
      {err && <p className="warn small" role="alert" data-testid="sites-err">{err}</p>}
    </section>
  );
}

/** Asked once: user name + password, straight to Windows. The boxes are emptied as soon as it is saved. */
function SavePassword({ lang, site, onDone, onError }: { lang: Lang; site: Site; onDone: (v: SitesView | null) => void; onError: (e: string) => void }) {
  const [user, setUser] = useState("");
  const [pass, setPass] = useState("");
  const save = () => sitesSavePassword(site.id, user, pass).then((v) => { setPass(""); onDone(v); }, (e) => { setPass(""); onError(String(e)); });
  return (
    <div className="ask small" role="dialog" aria-label={t(lang, "sites.saveAsk", { name: site.name })} data-testid="site-pw">
      <b>{t(lang, "sites.saveAsk", { name: site.name })}</b>
      <p className="mute">{t(lang, "sites.saveNote")}</p>
      <label>{t(lang, "sites.user")}<input dir="ltr" autoComplete="off" value={user} onChange={(e) => setUser(e.target.value)} data-testid="site-pw-user" /></label>
      <label>{t(lang, "sites.password")}<input dir="ltr" type="password" autoComplete="new-password" value={pass} onChange={(e) => setPass(e.target.value)} data-testid="site-pw-pass" /></label>
      <div className="row"><button className="gold" disabled={!pass} onClick={() => void save()} data-testid="site-pw-save">{t(lang, "sites.saveYes")}</button><button className="ghost" onClick={() => { setPass(""); onDone(null); }}>{t(lang, "sites.no")}</button></div>
    </div>
  );
}
