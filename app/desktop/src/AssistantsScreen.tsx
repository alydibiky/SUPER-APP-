// DS2 / DS2a (Ali's OK 2026-12-06): the Assistants screen — one assistant for each kind of work (its
// look, how it answers, the words that tell the app when to use it), and the brand kit saved once.
// Add, change, switch off, delete (asks first, with Undo). The store and every check are in Rust.
import { useEffect, useRef, useState } from "react";
import {
  addAssistant, BODY_FONTS, deleteAssistant, getBrand, HEAD_FONTS, listAssistants, logoUrl, removeLogo, restoreAssistant,
  setAssistantOn, setBrand, setLogo, THEME_COLORS, THEMES, updateAssistant, type Assistant, type Brand,
} from "./assistants";
import { asstError, initials, lookLine, splitWords, themeName, usedLine } from "./assistantsText";
import { t, type Key, type Lang } from "./i18n";

type Draft = { id: string; name: string; theme: string; answers: string; words: string };
const EMPTY: Draft = { id: "", name: "", theme: "nile", answers: "", words: "" };

function Swatch({ theme, brand }: { theme: string; brand: Brand | null }) {
  const c = theme === "brand" && brand ? [brand.colors.bg || "#FFFFFF", brand.colors.accent || "#0B5D63", brand.colors.ink || "#111111"].map((x) => (x.startsWith("#") ? x : "#" + x)) : THEME_COLORS[theme] ?? THEME_COLORS.nile;
  return <span className="swatches" aria-hidden="true">{c.map((x, i) => <i key={i} style={{ background: x }} />)}</span>;
}

function Editor({ lang, draft, onDone, onCancel }: { lang: Lang; draft: Draft; onDone: () => void; onCancel: () => void }) {
  const [d, setD] = useState(draft);
  const [err, setErr] = useState("");
  const save = async () => {
    const a: Assistant = { id: d.id, name: d.name, theme: d.theme, answers: d.answers, used_when: splitWords(d.words), on: true, uses: 0, created_ms: 0 };
    const r = d.id ? await updateAssistant(a) : await addAssistant(a);
    if ("err" in r) return setErr(asstError(lang, r.err));
    onDone();
  };
  return (
    <section className="card asstedit" data-testid="asst-editor">
      <div className="asstform">
        <label>{t(lang, "asst.name")}<input value={d.name} placeholder={t(lang, "asst.nameHint")} onChange={(e) => setD({ ...d, name: e.target.value })} dir="auto" data-testid="asst-name" /></label>
        <label>{t(lang, "asst.look")}
          <span className="row wrap looks" role="radiogroup">
            {THEMES.map((th) => (
              <button key={th} type="button" role="radio" aria-checked={d.theme === th} className={"look" + (d.theme === th ? " on" : "")} onClick={() => setD({ ...d, theme: th })} data-testid={"asst-look-" + th}>
                <Swatch theme={th} brand={null} />{themeName(lang, th)}
              </button>
            ))}
          </span>
        </label>
        <label>{t(lang, "asst.answers")}<textarea rows={2} value={d.answers} placeholder={t(lang, "asst.answersHint")} onChange={(e) => setD({ ...d, answers: e.target.value })} dir="auto" data-testid="asst-answers" /></label>
        <label>{t(lang, "asst.usedWhen")}<input value={d.words} placeholder={t(lang, "asst.wordsHint")} onChange={(e) => setD({ ...d, words: e.target.value })} dir="auto" data-testid="asst-words" /></label>
      </div>
      {err && <p className="warn small" data-testid="asst-error">{err}</p>}
      <div className="row wrap">
        <button className="gold" onClick={save} data-testid="asst-save">{t(lang, "asst.save")}</button>
        <button className="ghost" onClick={onCancel}>{t(lang, "asst.cancel")}</button>
      </div>
    </section>
  );
}

function BrandKit({ lang, brand, onSaved }: { lang: Lang; brand: Brand; onSaved: (b: Brand) => void }) {
  const [b, setB] = useState(brand);
  const [logo, setLogoUrl] = useState("");
  const [msg, setMsg] = useState<{ ok?: string; err?: string }>({});
  const file = useRef<HTMLInputElement>(null);
  useEffect(() => { logoUrl().then(setLogoUrl).catch(() => setLogoUrl("")); }, [brand.logo]);
  const save = () => setBrand(b).then((r) => ("err" in r ? setMsg({ err: asstError(lang, r.err) }) : (setMsg({ ok: t(lang, "brand.saved") }), onSaved(r.ok))));
  const pick = async (f: File | undefined) => {
    if (!f) return;
    const r = await setLogo(f);
    if ("err" in r) return setMsg({ err: asstError(lang, r.err) });
    setMsg({ ok: t(lang, "brand.saved") });
    onSaved(await getBrand());
  };
  const color = (k: keyof Brand["colors"]) => (
    <label key={k} className="colorpick">{t(lang, ("brand.c." + k) as Key)}
      <span className="row">
        <input type="color" value={"#" + ((b.colors[k] || "").replace("#", "") || "FFFFFF")} onChange={(e) => setB({ ...b, colors: { ...b.colors, [k]: e.target.value.slice(1).toUpperCase() } })} aria-label={t(lang, ("brand.c." + k) as Key)} />
        <input className="hex" dir="ltr" value={b.colors[k]} placeholder="—" onChange={(e) => setB({ ...b, colors: { ...b.colors, [k]: e.target.value } })} />
      </span>
    </label>
  );
  return (
    <section className="card brandkit" data-testid="brand-kit">
      <h2>{t(lang, "brand.title")}</h2>
      <p className="mute small">{t(lang, "brand.sub")}</p>
      <div className="brandgrid">
        <div className="logobox">
          {logo ? <img src={logo} alt={t(lang, "brand.logo")} data-testid="brand-logo" /> : <span className="mute small">{t(lang, "brand.noLogo")}</span>}
          <input ref={file} type="file" accept="image/png,image/jpeg" hidden onChange={(e) => pick(e.target.files?.[0])} data-testid="brand-logo-file" />
          <div className="row wrap">
            <button className="ghost" onClick={() => file.current?.click()}>{t(lang, "brand.logoPick")}</button>
            {logo && <button className="link" onClick={() => removeLogo().then(() => getBrand().then(onSaved))}>{t(lang, "brand.logoRemove")}</button>}
          </div>
        </div>
        <div className="asstform">
          <label>{t(lang, "brand.name")}<input value={b.name} onChange={(e) => setB({ ...b, name: e.target.value })} dir="auto" data-testid="brand-name" /></label>
          <label>{t(lang, "brand.nameAr")}<input value={b.name_ar} onChange={(e) => setB({ ...b, name_ar: e.target.value })} dir="rtl" /></label>
          <label>{t(lang, "brand.contact")}<input value={b.contact} placeholder={t(lang, "brand.contactHint")} onChange={(e) => setB({ ...b, contact: e.target.value })} dir="auto" /></label>
        </div>
      </div>
      <h3 className="small">{t(lang, "brand.colors")}</h3>
      <div className="row wrap colors">{(["bg", "ink", "accent", "second"] as const).map(color)}</div>
      <h3 className="small">{t(lang, "brand.fonts")}</h3>
      <div className="row wrap">
        <label>{t(lang, "brand.head")}<select value={b.head_font} onChange={(e) => setB({ ...b, head_font: e.target.value })}><option value="">{t(lang, "brand.fontAuto")}</option>{HEAD_FONTS.map((f) => <option key={f} value={f}>{f}</option>)}</select></label>
        <label>{t(lang, "brand.body")}<select value={b.body_font} onChange={(e) => setB({ ...b, body_font: e.target.value })}><option value="">{t(lang, "brand.fontAuto")}</option>{BODY_FONTS.map((f) => <option key={f} value={f}>{f}</option>)}</select></label>
      </div>
      {msg.err && <p className="warn small" data-testid="brand-error">{msg.err}</p>}
      {msg.ok && <p className="ok small">{msg.ok}</p>}
      <button className="gold" onClick={save} data-testid="brand-save">{t(lang, "asst.save")}</button>
    </section>
  );
}

export function AssistantsScreen({ lang }: { lang: Lang }) {
  const [list, setList] = useState<Assistant[] | null>(null);
  const [brand, setBrandState] = useState<Brand | null>(null);
  const [edit, setEdit] = useState<Draft | null>(null);
  const [ask, setAsk] = useState<Assistant | null>(null);
  const [gone, setGone] = useState<Assistant | null>(null);
  const [err, setErr] = useState("");
  const reload = () => listAssistants().then(setList).catch(() => setList([]));
  useEffect(() => { reload(); getBrand().then(setBrandState).catch(() => setBrandState(null)); }, []);

  if (!list) return null;
  const badge = initials(brand?.name ?? "", "");
  const del = (a: Assistant) => deleteAssistant(a.id).then(() => { setAsk(null); setGone(a); reload(); }, (e) => setErr(asstError(lang, String(e))));
  return (
    <div className="settings assistants" data-testid="assistants">
      <h1>{t(lang, "asst.title")}</h1>
      <p className="mute">{t(lang, "asst.sub")}</p>
      {gone && (
        <p className="small" data-testid="asst-gone">{t(lang, "asst.deleted", { name: gone.name })} · <button className="link" onClick={() => restoreAssistant(gone.id).then(() => { setGone(null); reload(); })} data-testid="asst-undo">{t(lang, "asst.undo")}</button></p>
      )}
      {err && <p className="warn small">{err}</p>}
      {list.length === 0 && !edit && <p className="mute small" data-testid="asst-none">{t(lang, "asst.none")}</p>}
      <div className="asstgrid">
        {list.map((a) => edit?.id === a.id ? (
          <Editor key={a.id} lang={lang} draft={edit} onDone={() => { setEdit(null); reload(); }} onCancel={() => setEdit(null)} />
        ) : (
          <section key={a.id} className={"card asst" + (a.on ? "" : " off")} data-testid="asst-card-row">
            <div className="row">
              <div className="badge" style={{ background: (THEME_COLORS[a.theme] ?? THEME_COLORS.nile)[0], color: (THEME_COLORS[a.theme] ?? THEME_COLORS.nile)[1] }} aria-hidden="true">{badge === "★" ? initials("", a.name) : badge}</div>
              <div className="grow">
                <div className="name" dir="auto">{a.name}</div>
                <div className="mute small">{usedLine(lang, a.uses)}</div>
              </div>
              <button className={"tag " + (a.on ? "t-ok" : "t-off")} aria-pressed={a.on} title={t(lang, a.on ? "asst.turnOff" : "asst.turnOn")} onClick={() => setAssistantOn(a.id, !a.on).then(reload)} data-testid="asst-onoff">{t(lang, a.on ? "asst.on" : "asst.off")}</button>
            </div>
            <dl className="brief">
              <dt>{t(lang, "asst.look")}</dt><dd><Swatch theme={a.theme} brand={brand} />{lookLine(lang, a.theme)}</dd>
              <dt>{t(lang, "asst.answers")}</dt><dd dir="auto">{a.answers || "—"}</dd>
              <dt>{t(lang, "asst.usedWhen")}</dt><dd dir="auto">{a.used_when.join(", ")}</dd>
            </dl>
            <div className="row wrap">
              <button className="ghost" onClick={() => setEdit({ id: a.id, name: a.name, theme: a.theme, answers: a.answers, words: a.used_when.join(", ") })} data-testid="asst-edit">{t(lang, "asst.edit")}</button>
              <button className="ghost coralbtn" onClick={() => setAsk(a)} data-testid="asst-delete">{t(lang, "asst.delete")}</button>
            </div>
            {ask?.id === a.id && (
              <div className="confirm small" role="alertdialog" data-testid="asst-delete-ask">
                <span>{t(lang, "asst.deleteAsk", { name: a.name })}</span>
                <button className="ghost coralbtn" onClick={() => del(a)} data-testid="asst-delete-yes">{t(lang, "asst.delete")}</button>
                <button className="ghost" onClick={() => setAsk(null)}>{t(lang, "asst.cancel")}</button>
              </div>
            )}
          </section>
        ))}
        {edit && !edit.id && <Editor lang={lang} draft={edit} onDone={() => { setEdit(null); reload(); }} onCancel={() => setEdit(null)} />}
      </div>
      {!edit && <button className="gold" onClick={() => setEdit({ ...EMPTY })} data-testid="asst-new">{t(lang, "asst.new")}</button>}
      {brand && <BrandKit key={brand.logo + brand.name} lang={lang} brand={brand} onSaved={setBrandState} />}
    </div>
  );
}
