// The line at the bottom of the Models screen (Ali's F1, OK U6–U9): older copies kept aside, and freeing them.
// Ask first; Recycle Bin first; "Delete for good" only after Windows refused (Rust checks that again).
import { useEffect, useState } from "react";
import { t, type Lang } from "./i18n";
import { dayText, gbText, oldFree, oldLine, oldView, type Copy, type OldView } from "./oldCopies";

export function OldCopiesLine({ lang, names }: { lang: Lang; names: Record<string, string> }) {
  const [v, setV] = useState<OldView | null>(null);
  const [ask, setAsk] = useState<Copy | null>(null);
  const [big, setBig] = useState<Copy | null>(null);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const refresh = () => oldView().then(setV).catch(() => {});
  useEffect(() => { refresh(); }, []);

  const free = (c: Copy, forGood: boolean) => {
    setBusy(true);
    oldFree(c.folder, forGood).then((r) => {
      setAsk(null);
      setBig(null);
      if (r.done === "too_big") setBig(c);
      else setNote({ ok: true, text: t(lang, r.done === "recycled" ? "old.moved" : "old.deleted", { gb: gbText(r.bytes) }) });
    }).catch((e) => { setAsk(null); setBig(null); setNote({ ok: false, text: t(lang, "old.failed", { why: String(e) }) }); })
      .finally(() => { setBusy(false); refresh(); });
  };

  const line = v ? oldLine(lang, v) : null;
  const first = v?.copies[0];
  const name = (c: Copy) => names[c.model] ?? c.model;
  return (
    <>
      {line && first && !ask && !big && (
        <section className="card row wrap" data-testid="old-copies">
          <span className="grow">📦 {line}</span>
          <button className="ghost" onClick={() => { setNote(null); setAsk(first); }} data-testid="old-free">{t(lang, "old.free")}</button>
        </section>
      )}
      {ask && (
        <section className="card warnc" data-testid="old-ask">
          <b>{t(lang, "old.askTitle")}</b>
          <span>{t(lang, ask.set_aside ? "old.askBody" : "old.askBodyNoDate", { model: name(ask), gb: gbText(ask.bytes), date: dayText(ask.set_aside) })}</span>
          <div className="row wrap oldbtns">
            <button className="gold" disabled={busy} onClick={() => free(ask, false)} data-testid="old-move">{t(lang, "old.move")}</button>
            <button className="ghost" disabled={busy} onClick={() => setAsk(null)}>{t(lang, "old.cancel")}</button>
          </div>
        </section>
      )}
      {big && (
        <section className="card warnc" data-testid="old-big">
          <b>{t(lang, "old.bigTitle")}</b>
          <span>{t(lang, "old.bigBody", { gb: gbText(big.bytes) })}</span>
          <div className="row wrap oldbtns">
            <button className="gold" disabled={busy} onClick={() => setBig(null)} data-testid="old-keep">{t(lang, "old.keep")}</button>
            <button className="ghost danger" disabled={busy} onClick={() => free(big, true)} data-testid="old-delete">{t(lang, "old.delete", { gb: gbText(big.bytes) })}</button>
          </div>
        </section>
      )}
      {note && <p className={note.ok ? "card okline small" : "warn small"} role="status" data-testid="old-note">{note.text}</p>}
    </>
  );
}
