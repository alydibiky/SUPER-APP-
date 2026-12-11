// Idea inbox (Ali's OK IB1 + IB2): one box for everything — type, paste a link or add a photo; the AI suggests tags
// (no folders, like mymind) and you can change them; find by any word or tag; "Make it a task" = a date + a reminder.
import { useEffect, useState } from "react";
import { t, type Lang } from "./i18n";
import { ideasAdd, ideasDelete, ideasList, ideasPhoto, ideasSuggest, ideasTags, ideasTask, matches, type Idea } from "./ideas";

function Photo({ name }: { name: string }) {
  const [src, setSrc] = useState("");
  useEffect(() => { ideasPhoto(name).then((b) => b && setSrc(`data:image/${name.endsWith(".png") ? "png" : "jpeg"};base64,${b}`)); }, [name]);
  return src ? <img className="ib-photo" src={src} alt="" /> : null;
}

export function IdeasScreen({ lang }: { lang: Lang }) {
  const [list, setList] = useState<Idea[]>([]);
  const [text, setText] = useState("");
  const [photo, setPhoto] = useState<string | undefined>();
  const [q, setQ] = useState("");
  const [msg, setMsg] = useState("");
  const [busy, setBusy] = useState(false);
  const [task, setTask] = useState<{ id: string; at: string; text: string } | null>(null);
  const [del, setDel] = useState<string | null>(null);
  const load = async () => setList(await ideasList());
  useEffect(() => { void load(); }, []);

  const add = async () => {
    setBusy(true); setMsg("");
    try {
      const link = /^https?:\/\/\S+$/.test(text.trim()) ? text.trim() : "";
      const tags = text.trim() ? await ideasSuggest(text).catch(() => []) : [];
      await ideasAdd(link ? "" : text, link, tags, photo);
      setText(""); setPhoto(undefined); await load(); setMsg(t(lang, "ib.saved"));
    } catch (e) {
      const code = String(e), known = ["empty", "not_a_picture", "photo_too_big", "too_long"] as const;
      setMsg((known as readonly string[]).includes(code) ? t(lang, `ib.e.${code as (typeof known)[number]}`) : code);
    } finally { setBusy(false); }
  };
  const shown = list.filter((i) => !q.trim() || matches(i, q));
  return (
    <div className="ideas" data-testid="ideas">
      <h1>{t(lang, "ib.title")}</h1>
      <div className="card ib-box">
        <textarea value={text} onChange={(e) => setText(e.target.value)} placeholder={t(lang, "ib.hint")} aria-label={t(lang, "ib.hint")} dir="auto" rows={2} data-testid="ib-text" />
        <div className="row wrap">
          <label className="ghost btnlike">📷 {t(lang, photo ? "ib.photoAdded" : "ib.photo")}<input type="file" accept="image/jpeg,image/png" hidden onChange={(e) => { const f = e.target.files?.[0]; if (!f) return; const r = new FileReader(); r.onload = () => setPhoto(String(r.result).split(",")[1]); r.readAsDataURL(f); }} data-testid="ib-photo" /></label>
          <span className="grow" />
          <button className="gold" disabled={busy || (!text.trim() && !photo)} onClick={() => void add()} data-testid="ib-add">{t(lang, busy ? "ib.saving" : "ib.add")}</button>
        </div>
      </div>
      {msg && <p className="small cn-note" role="status" data-testid="ib-msg">{msg}</p>}
      <input className="ln-search" value={q} onChange={(e) => setQ(e.target.value)} placeholder={t(lang, "ib.search")} aria-label={t(lang, "ib.search")} dir="auto" data-testid="ib-search" />
      <div className="ln-grid" data-testid="ib-grid">
        {shown.map((i) => (
          <article key={i.id} className="ln-tile" data-testid={"ib-" + i.id}>
            {i.photo && <Photo name={i.photo} />}
            {i.text && <span dir="auto">{i.text}</span>}
            {i.link && <a href={i.link} target="_blank" rel="noreferrer" className="small" dir="ltr">{i.link}</a>}
            <div className="row wrap">
              {i.tags.map((tg) => <button key={tg} className="chip" onClick={() => setQ(tg)}>{tg}</button>)}
              <button className="chip ghostchip" onClick={async () => { const t2 = prompt(t(lang, "ib.tagsAsk"), i.tags.join(", ")); if (t2 !== null) { await ideasTags(i.id, t2.split(",")); await load(); } }} aria-label={t(lang, "ib.editTags")}>✎</button>
            </div>
            {i.task ? <small className="okline">⏰ {t(lang, "ib.taskSet", { at: i.task.at.replace("T", " ") })}</small>
              : <button className="ghost mini" onClick={() => setTask({ id: i.id, at: "", text: i.text.slice(0, 120) })} data-testid={"ib-task-" + i.id}>{t(lang, "ib.makeTask")}</button>}
            {task?.id === i.id && (
              <div className="ib-taskform">
                <label className="small">{t(lang, "ib.when")}<input type="datetime-local" value={task.at} onChange={(e) => setTask({ ...task, at: e.target.value })} data-testid="ib-when" /></label>
                <label className="small">{t(lang, "ib.what")}<input value={task.text} onChange={(e) => setTask({ ...task, text: e.target.value })} dir="auto" /></label>
                <div className="row"><button className="gold mini" disabled={!task.at || !task.text.trim()} onClick={async () => { await ideasTask(task.id, task.at, task.text); setTask(null); await load(); setMsg(t(lang, "ib.taskDone")); }} data-testid="ib-task-save">{t(lang, "ib.setTask")}</button><button className="ghost mini" onClick={() => setTask(null)}>{t(lang, "au.cancel")}</button></div>
              </div>
            )}
            <button className="ghost mini danger" onClick={() => setDel(i.id)} data-testid={"ib-del-" + i.id}>{t(lang, "hm.delete")}</button>
            {del === i.id && <div className="card warn" role="alertdialog"><span>{t(lang, "ib.delAsk")}</span><div className="row"><button className="danger mini" onClick={async () => { await ideasDelete(i.id); setDel(null); await load(); }} data-testid="ib-delyes">{t(lang, "hm.delYes")}</button><button className="ghost mini" onClick={() => setDel(null)}>{t(lang, "au.cancel")}</button></div></div>}
          </article>
        ))}
        {shown.length === 0 && <p className="mute small">{t(lang, q ? "ln.noMatch" : "ib.none")}</p>}
      </div>
    </div>
  );
}
