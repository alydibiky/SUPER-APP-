// Connect Gmail: the one-time guide (Ali's GG2: a checklist with a picture of every Google step, the button circled;
// GG-U1…U4). Each step opens the right Google page in the browser; "I did it" ticks it. Step 6 keeps the Client ID
// and secret in Windows Credential Manager. Then Google's own sign-in, reading only.
import { useEffect, useState } from "react";
import { clientProblem, currentStep, gmailConnect, gmailOpen, gmailSaveClient, gmailTick, gmailView, STEPS, type GmailView } from "./gmail";
import { STRINGS, t, type Key, type Lang } from "./i18n";

/** An error code as words; one we don't know is shown as Google or Windows gave it (never a crash). */
export function errText(lang: Lang, e: unknown): string {
  const code = String(e).replace(/^Error: /, "");
  const k = ("gm.err." + code.split(":")[0]) as Key;
  return k in STRINGS.en ? t(lang, k) : code;
}

/** A simple drawing of the Google page for a step, with the thing to press circled in gold (not a screenshot). */
function StepPicture({ step, lang }: { step: number; lang: Lang }) {
  const fields: Record<number, string[]> = { 0: ["Project name: Super App"], 2: ["App name: Super App", "User support email", "Developer contact email"], 4: ["Application type: Desktop app", "Name: Super App"], 5: ["Client ID", "Client secret"] };
  const button = ["Create", "Enable", "Save", "Publish app", "Create", "Copy"][step];
  const title = ["New project", "Gmail API", "Branding", "Audience", "Create OAuth client ID", "OAuth client created"][step];
  const f = fields[step] ?? (step === 1 ? ["Gmail API · Google"] : ["Publishing status: Testing"]);
  return (
    <svg className="gm-pic" viewBox="0 0 320 170" role="img" aria-label={t(lang, "gm.picture", { page: title, button })} data-testid="gm-pic">
      <rect x="1" y="1" width="318" height="168" rx="8" className="gm-frame" />
      <rect x="1" y="1" width="318" height="22" rx="8" className="gm-bar" />
      <circle cx="12" cy="12" r="3" className="gm-dot" /><circle cx="22" cy="12" r="3" className="gm-dot" /><circle cx="32" cy="12" r="3" className="gm-dot" />
      <text x="44" y="16" className="gm-small">console.cloud.google.com</text>
      <text x="14" y="44" className="gm-title">{title}</text>
      {f.map((x, i) => (<g key={i}><rect x="14" y={56 + i * 26} width="200" height="20" rx="4" className="gm-field" /><text x="20" y={70 + i * 26} className="gm-small">{x}</text></g>))}
      <rect x="226" y="128" width="80" height="26" rx="13" className="gm-btn" />
      <text x="266" y="145" textAnchor="middle" className="gm-btntext">{button}</text>
      <ellipse cx="266" cy="141" rx="50" ry="22" className="gm-ring" />
    </svg>
  );
}
export function GmailGuide({ lang, onConnected, onClose }: { lang: Lang; onConnected: () => void; onClose: () => void }) {
  const [v, setV] = useState<GmailView | null>(null);
  const [at, setAt] = useState(0);
  const [id, setId] = useState("");
  const [secret, setSecret] = useState("");
  const [msg, setMsg] = useState("");
  const [waiting, setWaiting] = useState(false);
  useEffect(() => { gmailView().then((nv) => { setV(nv); setAt(currentStep(nv)); }).catch(() => {}); }, []);
  if (!v) return null;
  const tick = async (done: boolean) => {
    await gmailTick(at, done);
    const nv = await gmailView();
    setV(nv);
    if (done && at < STEPS - 1) setAt(at + 1);
  };
  const save = async () => {
    const p = clientProblem(id, secret);
    if (p) { setMsg(errText(lang, p)); return; }
    try { await gmailSaveClient(id, secret); setSecret(""); setMsg(t(lang, "gm.saved")); setV(await gmailView()); }
    catch (e) { setMsg(errText(lang, e)); }
  };
  const connect = async () => {
    setWaiting(true); setMsg("");
    try { await gmailConnect(false); onConnected(); }
    catch (e) { setMsg(errText(lang, e)); }
    finally { setWaiting(false); }
  };
  const stepKey = (i: number, part: "t" | "d") => `gm.s${i + 1}.${part}` as Key;
  return (
    <div className="gm-guide" data-testid="gm-guide">
      <div className="row wrap gm-head"><b>{t(lang, "gm.title")}</b><span className="mute small">{t(lang, "gm.stepOf", { n: at + 1, m: STEPS })}</span></div>
      <div className="gm-two">
        <div className="gm-now" data-testid="gm-now">
          <b>{t(lang, stepKey(at, "t"))}</b>
          <p className="small">{t(lang, stepKey(at, "d"))}</p>
          <StepPicture step={at} lang={lang} />
          {at < STEPS - 1 ? (
            <div className="row wrap">
              <button className="gold" onClick={() => void gmailOpen(v.pages[at] ?? "").catch(() => {})} data-testid="gm-open">{t(lang, "gm.open")}</button>
              <button className="ghost" onClick={() => void tick(!v.steps[at])} data-testid="gm-did">{t(lang, v.steps[at] ? "gm.undo" : "gm.did")}</button>
            </div>
          ) : (
            <div className="gm-keys">
              <label className="small">{t(lang, "gm.id")}<input value={id} onChange={(e) => setId(e.target.value)} placeholder="1234-abc.apps.googleusercontent.com" dir="ltr" data-testid="gm-id" /></label>
              <label className="small">{t(lang, "gm.secret")}<input value={secret} onChange={(e) => setSecret(e.target.value)} type="password" autoComplete="off" dir="ltr" data-testid="gm-secret" /></label>
              <div className="row wrap">
                <button className="gold" onClick={() => void save()} disabled={!id.trim() || !secret.trim()} data-testid="gm-save">{t(lang, "gm.save")}</button>
                <button className="ghost" onClick={() => void gmailOpen(v.pages[5] ?? "").catch(() => {})}>{t(lang, "gm.open")}</button>
              </div>
              <p className="small mute">🔒 {t(lang, "gm.keysPriv")}</p>
            </div>
          )}
        </div>
        <ol className="gm-list" data-testid="gm-list">
          {Array.from({ length: STEPS }, (_, i) => (
            <li key={i} className={(v.steps[i] ? "done " : "") + (i === at ? "at" : "")}>
              <button className="link" onClick={() => setAt(i)} data-testid={"gm-step-" + (i + 1)}><span className="gm-n">{v.steps[i] ? "✓" : i + 1}</span> {t(lang, stepKey(i, "t"))}</button>
            </li>
          ))}
        </ol>
      </div>
      {v.client_saved && (
        <div className="gm-connect" data-testid="gm-connect-box">
          <p className="small">{t(lang, "gm.warn")}</p>
          <div className="row wrap">
            <button className="gold" onClick={() => void connect()} disabled={waiting} data-testid="gm-connect">{t(lang, waiting ? "gm.waiting" : "gm.connect")}</button>
            <button className="ghost" onClick={onClose}>{t(lang, "sc.cancel")}</button>
          </div>
        </div>
      )}
      {!v.client_saved && <button className="ghost gm-later" onClick={onClose} data-testid="gm-later">{t(lang, "gm.later")}</button>}
      {msg && <p className="small cn-note" role="status" data-testid="gm-msg">{msg}</p>}
    </div>
  );
}
