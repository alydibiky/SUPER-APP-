// "What happened" (A4, Ali's OK 2026-12-06: A-U1–U5): everything the app did, newest first, grouped by
// day, with filter chips and search; Open / Undo / Put back where it makes sense; and the Backups card:
// Back up now, Restore… (asks; today's data is backed up first). All on this laptop.
import { useEffect, useState } from "react";
import { FILTERS, activityList, backupNow, backupRestore, backupsList, type ActEvent, type BackupInfo } from "./activity";
import { actAction, actIcon, actLine, actTime, backupError, backupLast, backupRow, byDay, dayHeading, restoreAsk } from "./actText";
import { fileOpen, memoryUndo } from "./chat";
import { deleteAssistant } from "./assistants";
import { memoryRestore } from "./memory";
import { t, type Key, type Lang } from "./i18n";

export function ActivityScreen({ lang }: { lang: Lang }) {
  const [filter, setFilter] = useState<string>("all");
  const [q, setQ] = useState("");
  const [list, setList] = useState<ActEvent[] | null>(null);
  const [backups, setBackups] = useState<BackupInfo[]>([]);
  const [done, setDone] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<{ ok?: string; err?: string } | null>(null);
  const [pick, setPick] = useState(false);
  const [ask, setAsk] = useState<BackupInfo | null>(null);
  const reload = () => {
    activityList(filter, q).then(setList).catch(() => setList([]));
    backupsList().then(setBackups).catch(() => setBackups([]));
  };
  useEffect(reload, [filter, q]);

  const key = (e: ActEvent) => `${e.ms}-${e.what}-${e.text}`;
  const act = (e: ActEvent) => {
    const a = actAction(e);
    const p = a === "open" ? fileOpen(e.path!, false) : a === "undo" && e.assistant ? deleteAssistant(e.assistant) : a === "undo" ? Promise.all((e.ids ?? []).map(memoryUndo)) : a === "putback" ? Promise.all((e.ids ?? []).map(memoryRestore)) : Promise.resolve();
    Promise.resolve(p).then(() => a !== "open" && setDone((d) => ({ ...d, [key(e)]: a === "undo" ? t(lang, e.assistant ? "happened.asstUndone" : "happened.undone") : t(lang, "happened.putBack") })), () => setDone((d) => ({ ...d, [key(e)]: t(lang, "happened.failed") })));
  };
  const now = () => { setBusy(true); setMsg(null); backupNow().then(() => { setMsg({ ok: t(lang, "backup.made") }); reload(); }, (e) => setMsg({ err: backupError(lang, String(e)) })).finally(() => setBusy(false)); };
  const restore = (b: BackupInfo) => { setBusy(true); setMsg(null); backupRestore(b.name).then(() => { setAsk(null); setPick(false); setMsg({ ok: t(lang, "backup.restored") }); reload(); }, (e) => { setAsk(null); setMsg({ err: backupError(lang, String(e)) }); }).finally(() => setBusy(false)); };

  if (!list) return null;
  return (
    <div className="settings activity" data-testid="activity">
      <h1>{t(lang, "feat.activity")}</h1>
      <p className="mute">{t(lang, "happened.sub")}</p>
      <div className="row">
        <input className="search grow" type="search" dir="auto" value={q} onChange={(e) => setQ(e.target.value)} placeholder={"🔍 " + t(lang, "happened.search")} aria-label={t(lang, "happened.search")} data-testid="act-search" />
      </div>
      <div className="chips" role="group" aria-label={t(lang, "happened.filters")}>
        {FILTERS.map((f) => <button key={f} className={"chip" + (filter === f ? " on" : "")} aria-pressed={filter === f} onClick={() => setFilter(f)} data-testid={"act-f-" + f}>{t(lang, ("happened.f." + f) as Key)}</button>)}
      </div>
      <section className="card actlist" data-testid="act-list">
        {list.length === 0 && <p className="mute small" data-testid="act-none">{t(lang, q.trim() || filter !== "all" ? "happened.noMatch" : "happened.none")}</p>}
        {byDay(list).map((day) => (
          <div key={day[0].ms} className="actday">
            <h2>{dayHeading(lang, day[0].ms)}</h2>
            {day.map((e) => {
              const l = actLine(lang, e);
              const a = actAction(e);
              const d = done[key(e)];
              return (
                <div key={key(e)} className="actrow" data-testid={"act-" + e.what}>
                  <time>{actTime(lang, e.ms)}</time>
                  <span aria-hidden="true">{actIcon(e)}</span>
                  <div className="grow"><div dir="auto">{l.main}</div>{l.sub && <div className="mute small" dir="auto">{l.sub}</div>}</div>
                  {d ? <span className="mute small">{d}</span> : a && <button className="link" onClick={() => act(e)} data-testid={"act-do-" + a}>{t(lang, ("happened.do." + a) as Key)}</button>}
                </div>
              );
            })}
          </div>
        ))}
      </section>
      <section className="card backups" data-testid="backups">
        <div className="row wrap">
          <div className="grow">
            <h2>🛟 {t(lang, "backup.title")}</h2>
            <div className="small" data-testid="backup-last">{backupLast(lang, backups)}</div>
            <div className="mute small">{t(lang, "backup.rule")}</div>
            <div className="mute small">{t(lang, "backup.where")}</div>
          </div>
          <button className="ghost" disabled={busy} onClick={now} data-testid="backup-now">{t(lang, "backup.now")}</button>
          <button className="ghost" disabled={busy || !backups.length} onClick={() => setPick(!pick)} data-testid="backup-restore">{t(lang, "backup.restore")}</button>
        </div>
        {msg?.ok && <p className="ok small" data-testid="backup-ok">{msg.ok}</p>}
        {msg?.err && <p className="warn small" data-testid="backup-err">⚠ {msg.err}</p>}
        {pick && !ask && (
          <ul className="lines backuplist" data-testid="backup-list">
            {backups.map((b) => <li key={b.name}><button className="link" onClick={() => setAsk(b)}>{backupRow(lang, b)}</button></li>)}
          </ul>
        )}
        {ask && (
          <div className="confirm small" role="alertdialog" data-testid="backup-ask">
            <b>{restoreAsk(lang, ask)}</b>
            <span>{t(lang, "backup.restoreSub")}</span>
            <div className="row wrap"><button className="gold" disabled={busy} onClick={() => restore(ask)} data-testid="backup-ask-yes">{t(lang, "backup.restoreYes")}</button><button className="ghost" onClick={() => setAsk(null)}>{t(lang, "facts.cancel")}</button></div>
          </div>
        )}
      </section>
    </div>
  );
}
