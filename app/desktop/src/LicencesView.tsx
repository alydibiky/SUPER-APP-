// Settings → About → Open-source licences (Ali's A1 + A3, OK U1–U5): grouped by part of the app, each group folded
// until pressed; the search opens only the groups with a match; a part shows its full licence text.
import { useEffect, useMemo, useState } from "react";
import { getVersion } from "@tauri-apps/api/app";
import { inTauri } from "./engine";
import { t, type Lang } from "./i18n";
import { groups, kindKey, licenceText, loadLicences, marks, type Licences, type Part } from "./licences";

function Marked({ text, q }: { text: string; q: string }) {
  return <>{marks(text, q).map((m, i) => (m.hit ? <mark key={i}>{m.t}</mark> : <span key={i}>{m.t}</span>))}</>;
}

/** The About card in Settings: the version and one button (U1). */
export function AboutSection({ lang, onLicences }: { lang: Lang; onLicences: () => void }) {
  const [v, setV] = useState("0.1.0");
  const [n, setN] = useState<number | null>(null);
  useEffect(() => {
    if (inTauri()) getVersion().then(setV).catch(() => {});
    loadLicences().then((d) => setN(d.parts.length)).catch(() => {});
  }, []);
  return (
    <section className="card" aria-labelledby="set-about" data-testid="about">
      <h2 id="set-about">ℹ {t(lang, "about.title")}</h2>
      <span className="mute">{t(lang, "about.version", { v })}</span>
      <div><button className="ghost" onClick={onLicences} data-testid="lic-open">{t(lang, "lic.button", { n: n ?? "…" })} ›</button></div>
    </section>
  );
}

export function LicencesView({ lang, onBack }: { lang: Lang; onBack: () => void }) {
  const [doc, setDoc] = useState<Licences | null>(null);
  const [failed, setFailed] = useState(false);
  const [q, setQ] = useState("");
  const [open, setOpen] = useState<string[]>([]);
  const [part, setPart] = useState<Part | null>(null);
  useEffect(() => { loadLicences().then(setDoc).catch(() => setFailed(true)); }, []);
  const gs = useMemo(() => (doc ? groups(doc, q) : []), [doc, q]);

  if (failed) return <div className="lic"><button className="ghost" onClick={onBack}>‹ {t(lang, "lic.back")}</button><p className="warn">{t(lang, "lic.failed")}</p></div>;
  if (!doc) return <p className="mute">…</p>;

  if (part) return (
    <div className="lic" data-testid="lic-part">
      <button className="ghost" onClick={() => setPart(null)}>‹ {t(lang, "lic.back")}</button>
      <h2 dir="ltr">{part.name} {part.version}</h2>
      <p className="mute small" dir="ltr">{licenceText(part.licence)} · {t(lang, kindKey(part.kind))}</p>
      {part.texts.length === 0 && <p className="warn small">{t(lang, "lic.noText")}</p>}
      {part.texts.map((id) => {
        const x = doc.texts[id];
        return x ? <section key={id} className="card"><b className="small" dir="ltr">{x.name}</b><pre className="lictext" dir="ltr">{x.text}</pre></section> : null;
      })}
    </div>
  );

  const searching = q.trim() !== "";
  const found = gs.reduce((a, g) => a + g.parts.length, 0);
  return (
    <div className="lic" data-testid="licences">
      <div className="row"><button className="ghost" onClick={onBack}>‹ {t(lang, "lic.back")}</button></div>
      <h1>{t(lang, "lic.title", { n: doc.parts.length })}</h1>
      <p className="mute small">✓ {t(lang, "lic.safe")}</p>
      <input className="licsearch" type="search" value={q} onChange={(e) => setQ(e.target.value)} placeholder={t(lang, "lic.search")} aria-label={t(lang, "lic.search")} data-testid="lic-search" />
      {gs.filter((g) => !searching || g.parts.length > 0).map((g) => {
        const isOpen = searching || open.includes(g.kind);
        return (
          <section key={g.kind} className={"licgroup" + (isOpen ? " open" : "")} data-testid={`lic-${g.kind}`}>
            <button className="lichead" aria-expanded={isOpen} disabled={searching} onClick={() => setOpen(isOpen ? open.filter((k) => k !== g.kind) : [...open, g.kind])}>
              <span>{isOpen ? "▾" : "▸"} {t(lang, kindKey(g.kind))}</span>
              <span className="chip calm">{searching ? t(lang, "lic.of", { n: g.parts.length, of: g.total }) : g.total}</span>
            </button>
            {isOpen && g.parts.map((p) => (
              <button key={`${p.name}@${p.version}`} className="licrow" onClick={() => setPart(p)} dir="ltr">
                <span><b><Marked text={p.name} q={q} /></b> {p.version}<br /><small className="mute"><Marked text={licenceText(p.licence)} q={q} /></small></span>
                <span aria-hidden="true">›</span>
              </button>
            ))}
          </section>
        );
      })}
      {searching && <p className="mute small">{found === 0 ? t(lang, "lic.none", { q: q.trim() }) : found === 1 ? t(lang, "lic.found1") : t(lang, "lic.found", { n: found })}</p>}
    </div>
  );
}
