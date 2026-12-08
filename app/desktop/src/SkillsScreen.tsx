// Skills (K-U1, K-U3, K-U4, K-U5; Ali's picks 2026-12-05: "exactly like Claude"): your skills and the
// built-in ones, each with an on/off switch; Upload (.zip or SKILL.md made in Claude); Create with AI
// (opens the chat, where the skill creator asks a few questions); Download for Claude (.zip).
// Risky steps ask first: Replace (old one to the skills trash) and Remove (to the skills trash).
import { useEffect, useRef, useState } from "react";
import { exportSkill, importSkill, listSkills, readSkill, removeSkill, setSkillOn, type SkillRow } from "./skills";
import { existsName, skillError, skillMeta } from "./skillsText";
import { t, type Lang } from "./i18n";

const LTR = (s: string) => "⁨" + s + "⁩";

export function SkillsScreen({ lang, onCreate }: { lang: Lang; onCreate: () => void }) {
  const [rows, setRows] = useState<SkillRow[] | null>(null);
  const [open, setOpen] = useState<Record<string, string>>({});
  const [msg, setMsg] = useState<{ ok?: string; err?: string } | null>(null);
  const [ask, setAsk] = useState<{ kind: "replace"; file: File; name: string } | { kind: "remove"; name: string } | null>(null);
  const fileRef = useRef<HTMLInputElement>(null);
  const reload = () => listSkills().then(setRows).catch(() => setRows([]));
  useEffect(() => { reload(); }, []);

  const upload = (file: File, replace = false) => importSkill(file, replace).then((r) => {
    if ("ok" in r) { setMsg({ ok: t(lang, "skills.added", { name: LTR(r.ok) }) }); setAsk(null); return reload(); }
    const n = existsName(r.err);
    if (n) return setAsk({ kind: "replace", file, name: n });
    setAsk(null);
    setMsg({ err: skillError(lang, r.err) });
  });
  const toggle = (r: SkillRow) => setSkillOn(r.name, !r.on).then(reload).catch((e) => setMsg({ err: skillError(lang, String(e)) }));
  const show = (name: string) => {
    if (open[name] !== undefined) { const o = { ...open }; delete o[name]; return setOpen(o); }
    readSkill(name).then((b) => setOpen((o) => ({ ...o, [name]: b }))).catch((e) => setMsg({ err: skillError(lang, String(e)) }));
  };
  const download = (name: string) => exportSkill(name).then((r) => setMsg("ok" in r ? { ok: t(lang, "skills.saved", { path: LTR(r.ok) }) } : { err: skillError(lang, r.err) }));
  const remove = (name: string) => removeSkill(name).then(() => { setAsk(null); return reload(); }).catch((e) => { setAsk(null); setMsg({ err: skillError(lang, String(e)) }); });

  if (!rows) return null;
  const mine = rows.filter((r) => !r.built_in);
  const builtIn = rows.filter((r) => r.built_in);
  const Row = ({ r }: { r: SkillRow }) => (
    <li className="skill" data-testid={"skill-" + r.name}>
      <div className="row wrap">
        <div className="grow">
          <b dir="ltr">{r.name}</b>
          <div className="small" dir="auto">{r.description}</div>
          {skillMeta(lang, r.files, r.has_scripts).map((l, k) => <div key={k} className="mute small">{l}</div>)}
        </div>
        <button className={"toggle" + (r.on ? " on" : "")} role="switch" aria-checked={r.on} aria-label={r.name} onClick={() => toggle(r)} data-testid={"skill-on-" + r.name}>
          <i aria-hidden="true" /><span className="mute">{t(lang, r.on ? "skills.on" : "skills.off")}</span>
        </button>
      </div>
      <div className="row wrap small">
        <button className="ghost" onClick={() => show(r.name)} data-testid={"skill-show-" + r.name}>{t(lang, open[r.name] !== undefined ? "skills.hide" : "skills.show")}</button>
        <button className="ghost" onClick={() => download(r.name)} data-testid={"skill-download-" + r.name}>{t(lang, "skills.download")}</button>
        {!r.built_in && <button className="ghost" onClick={() => setAsk({ kind: "remove", name: r.name })} data-testid={"skill-remove-" + r.name}>{t(lang, "skills.remove")}</button>}
      </div>
      {ask?.kind === "remove" && ask.name === r.name && (
        <div className="confirm small" role="alertdialog" data-testid="skill-remove-ask">
          <span>{t(lang, "skills.removeAsk", { name: LTR(r.name) })}</span>
          <div className="row wrap"><button className="gold" onClick={() => remove(r.name)} data-testid="skill-remove-yes">{t(lang, "skills.remove")}</button><button className="ghost" onClick={() => setAsk(null)}>{t(lang, "skills.cancel")}</button></div>
        </div>
      )}
      {open[r.name] !== undefined && <pre className="skillbody small" dir="auto" data-testid={"skill-body-" + r.name}>{open[r.name]}</pre>}
    </li>
  );
  return (
    <div className="settings skills" data-testid="skills">
      <div className="row wrap">
        <h1 className="grow">{t(lang, "skills.title")}</h1>
        <button className="ghost" onClick={() => fileRef.current?.click()} data-testid="skill-upload">{t(lang, "skills.upload")}</button>
        <button className="gold" onClick={onCreate} data-testid="skill-create">{t(lang, "skills.create")}</button>
        <input ref={fileRef} type="file" accept=".zip,.md,text/markdown,application/zip" hidden data-testid="skill-file"
          onChange={(e) => { const f = e.target.files?.[0]; e.target.value = ""; if (f) { setMsg(null); upload(f); } }} />
      </div>
      <p className="mute">{t(lang, "skills.sub")}</p>
      {msg?.ok && <p className="ok small" data-testid="skills-ok">{msg.ok}</p>}
      {msg?.err && <p className="warn small" data-testid="skills-err">⚠ {msg.err}</p>}
      {ask?.kind === "replace" && (
        <div className="confirm small" role="alertdialog" data-testid="skill-replace-ask">
          <span>{skillError(lang, "exists:" + ask.name)}</span>
          <div className="row wrap"><button className="gold" onClick={() => upload(ask.file, true)} data-testid="skill-replace-yes">{t(lang, "skills.replace")}</button><button className="ghost" onClick={() => setAsk(null)}>{t(lang, "skills.cancel")}</button></div>
        </div>
      )}
      <section className="card">
        <h2>{t(lang, "skills.mine")}</h2>
        {mine.length ? <ul className="skilllist">{mine.map((r) => <Row key={r.name} r={r} />)}</ul> : <p className="mute small">{t(lang, "skills.none")}</p>}
      </section>
      <section className="card">
        <h2>{t(lang, "skills.builtIn")}</h2>
        <ul className="skilllist">{builtIn.map((r) => <Row key={r.name} r={r} />)}</ul>
      </section>
    </div>
  );
}
