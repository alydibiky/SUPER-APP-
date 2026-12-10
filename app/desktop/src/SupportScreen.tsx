// Support helper board (SU-U1…SU-U5). Three columns Needs you · Drafts · Answered (+ a folded No reply needed); drag a
// card to move it; on a phone-width window one column at a time, chosen by the chips. Every rule is decided in
// board.py (through Rust); this screen only shows it and passes Ali's presses on.
import { useEffect, useState } from "react";
import { t, type Key, type Lang } from "./i18n";
import { COLUMNS, TRUST, aiBusy, aiLine, canMove, dayOf, morningDue, onSupChanged, supApprove, supDecide, supDraft, supFetch, supMove, supOpen, supStop, supView, type Column, type SupAnswer, type SupCard, type SupView } from "./support";

const errLine = (lang: Lang, e: unknown): string => {
  const why = String(e);
  const k = `sup.err.${why}` as Key;
  return k in { "sup.err.sending_off": 1, "sup.err.always_you": 1, "sup.err.already_sent": 1, "sup.err.already_answered": 1, "sup.err.empty": 1,
    "sup.err.gmail_not_connected": 1, "sup.err.gmail_sign_in_not_built": 1, "sup.err.send_it_first": 1, "sup.err.not_a_draft": 1 } ? t(lang, k) : t(lang, "sup.err.other", { why });
};

export function kindLine(lang: Lang, c: SupCard, answers: SupAnswer[]): string {
  const a = answers.find((x) => x.id === c.answer);
  if (c.kind === "always") return t(lang, "sup.kind.always", { why: c.reasons.map((r) => t(lang, `sup.why.${r}` as Key)).join(" · ") || t(lang, "sup.why.money") });
  if (c.kind === "approved" && a) return t(lang, "sup.kind.approved", { name: a.name, n: c.trust ?? a.ok, of: TRUST });
  if (c.kind === "auto" && a) return t(lang, "sup.kind.auto", { name: a.name });
  if (c.kind === "approved" || c.kind === "auto") return t(lang, "sup.kind.draft");
  return t(lang, `sup.kind.${c.kind}` as Key);
}

export function BoardCard({ lang, c, answers, onMove, onDecide, onAsk, onApprove, onOpen = () => {}, onDraft = () => {} }: {
  lang: Lang; c: SupCard; answers: SupAnswer[]; onMove: (to: Column) => void; onDecide: (act: "send" | "edit" | "dont", text: string | null) => void;
  onAsk: () => void; onApprove: () => void; onOpen?: () => void; onDraft?: () => void;
}) {
  const [edit, setEdit] = useState<string | null>(null);
  const [shown, setShown] = useState(false);
  const warn = c.kind === "always" || c.kind === "hard";
  const ai = aiLine(c);
  // opening the card (reading the email, or writing yourself) stops the AI on it
  const open = () => { if (aiBusy(c)) onOpen(); };
  return (
    <article className={"sup-card" + (warn ? " warn" : "")} draggable onDragStart={(e) => { e.dataTransfer.setData("text/plain", c.id); e.dataTransfer.effectAllowed = "move"; }}
      data-testid={`sup-card-${c.id}`} data-kind={c.kind}>
      <div className="sup-top"><b dir="auto">{c.from}</b><span className={"chip " + (warn ? "warn" : c.column === "answered" ? "ok" : "calm")}>{kindLine(lang, c, answers)}</span></div>
      <button className="sup-subj linkish" dir="auto" aria-expanded={shown} onClick={() => { setShown(!shown); if (!shown) open(); }} data-testid={`sup-open-${c.id}`}>{c.subject}</button>
      {shown && <p dir="auto" className="small sup-body" data-testid={`sup-body-${c.id}`}>{c.body}</p>}
      {ai && <p className={"small sup-ai " + (ai.key === "sup.ai.needs_you" ? "warn" : ai.key === "sup.ai.done" ? "mute" : "work")} role="status" data-testid={`sup-ai-${c.id}`} data-state={c.ai?.state}>
        {ai.key === "sup.ai.writing" && <span className="sup-dot" aria-hidden="true" />}{t(lang, ai.key, { why: ai.why ?? "" })}</p>}
      {c.column === "drafts" && c.draft && edit === null && <p dir="auto" className="mute small sup-draft">{c.draft}</p>}
      {edit !== null && (
        <div className="sup-edit">
          <textarea dir="auto" value={edit} onChange={(e) => setEdit(e.target.value)} aria-label={t(lang, "sup.write")} data-testid={`sup-text-${c.id}`} />
          <div className="sup-acts">
            <button className="gold" onClick={() => onDecide("edit", edit)} data-testid={`sup-sendedit-${c.id}`}>{t(lang, "sup.sendEdited")}</button>
            <button className="ghost" onClick={() => setEdit(null)}>{t(lang, "sup.cancel")}</button>
          </div>
        </div>
      )}
      {edit === null && (
        <div className="sup-acts">
          {c.column === "drafts" && c.draft && <>
            <button className="gold" onClick={() => onDecide("send", null)} data-testid={`sup-send-${c.id}`}>{t(lang, "sup.send")}</button>
            <button className="ghost" onClick={() => setEdit(c.draft)} data-testid={`sup-edit-${c.id}`}>{t(lang, "sup.edit")}</button>
            <button className="ghost" onClick={() => onDecide("dont", null)} data-testid={`sup-dont-${c.id}`}>{t(lang, "sup.dont")}</button>
          </>}
          {c.column === "drafts" && !c.draft && c.kind !== "always" && !aiBusy(c) && <button className="ghost" onClick={onDraft} data-testid={`sup-draft-${c.id}`}>{t(lang, "sup.writeDraft")}</button>}
          {c.column === "drafts" && !c.draft && c.kind !== "always" && <button className="ghost" onClick={() => { open(); setEdit(""); }} data-testid={`sup-myself-${c.id}`}>{t(lang, "sup.myself")}</button>}
          {c.column === "needs_you" && c.ask_claude && <button className="ghost" onClick={onAsk} data-testid={`sup-ask-${c.id}`}>{t(lang, "sup.askClaude")}</button>}
          {(c.column === "needs_you" || (c.column === "drafts" && c.kind === "always")) && <button className="ghost" onClick={() => setEdit("")} data-testid={`sup-write-${c.id}`}>{t(lang, "sup.write")}</button>}
          {c.column === "answered" && c.sent_by === "ali" && !c.answer && c.kind !== "always" && <button className="ghost" onClick={onApprove}>{t(lang, "sup.approve")}</button>}
          <select className="sup-move" value="" onChange={(e) => e.target.value && onMove(e.target.value as Column)} aria-label={t(lang, "sup.moveTo")} data-testid={`sup-move-${c.id}`}>
            <option value="">{t(lang, "sup.moveTo")}</option>
            {COLUMNS.filter((to) => canMove(c, to)).map((to) => <option key={to} value={to}>{t(lang, `sup.col.${to}` as Key)}</option>)}
          </select>
        </div>
      )}
    </article>
  );
}

export function SupportScreen({ lang, onAsk }: { lang: Lang; onAsk: (text: string) => void }) {
  const [v, setV] = useState<SupView | null>(null);
  const [note, setNote] = useState("");
  const [col, setCol] = useState<Column>("needs_you");
  const [over, setOver] = useState<Column | null>(null);
  const today = dayOf(new Date());
  const load = () => supView(today).then(setV).catch((e) => setNote(errLine(lang, e)));
  useEffect(() => {
    load();
    // the laptop's model finished a draft: show it
    const off = onSupChanged(() => { load(); });
    return () => { off.then((f) => f()); };
  }, []);
  const act = (p: Promise<unknown>, ok = "") => p.then(() => { setNote(ok); return load(); }).catch((e) => setNote(errLine(lang, e)));
  if (!v) return <p className="mute">…</p>;
  const by = (c: Column) => v.cards.filter((x) => x.column === c);
  const n = (c: Column) => by(c).length;
  const drop = (to: Column, id: string) => {
    setOver(null);
    const c = v.cards.find((x) => x.id === id);
    if (!c || c.column === to) return;
    if (!canMove(c, to)) { setNote(errLine(lang, c.kind === "always" ? "always_you" : "already_sent")); return; }
    act(supMove(id, to));
  };
  const column = (c: Column) => (
    <section key={c} className={"sup-col" + (over === c ? " over" : "")} data-on={col === c} data-testid={`sup-col-${c}`}
      onDragOver={(e) => { e.preventDefault(); setOver(c); }} onDragLeave={() => setOver(null)} onDrop={(e) => { e.preventDefault(); drop(c, e.dataTransfer.getData("text/plain")); }}>
      <h2>{t(lang, "sup.colCount", { name: t(lang, `sup.col.${c}` as Key), n: n(c) })}</h2>
      {by(c).length === 0 && <p className="mute small">{t(lang, "sup.empty")}</p>}
      {by(c).map((x) => (
        <BoardCard key={x.id} lang={lang} c={x} answers={v.answers} onMove={(to) => drop(to, x.id)} onDecide={(a, text) => act(supDecide(x.id, a, text, today))}
          onAsk={() => onAsk(`${x.from}: ${x.subject}\n\n${x.body}`)} onApprove={() => act(supApprove(x.id, x.subject))}
          onOpen={() => act(supOpen(x.id))} onDraft={() => act(supDraft(x.id), t(lang, "sup.queuedNote"))} />
      ))}
    </section>
  );
  const s = v.summary.counts;
  return (
    <div className="sup" data-testid="support-screen">
      <header>
        <h1>{t(lang, "sup.title")}</h1>
        <p className="mute">{t(lang, "sup.sub")}</p>
      </header>
      <div className="sup-gmail card">
        <span data-testid="sup-gmail">{v.gmail === "sending" ? t(lang, "sup.gmail.sending", { n: TRUST }) : t(lang, `sup.gmail.${v.gmail}` as Key)}</span>
        <button className="ghost" onClick={() => supFetch(today).then((k) => { setNote(t(lang, "sup.checked", { n: k })); return load(); }).catch((e) => setNote(errLine(lang, e)))} data-testid="sup-fetch">{t(lang, "sup.check")}</button>
      </div>
      {note && <p className="sup-note" role="status" data-testid="sup-note">{note}</p>}
      <div className="chips sup-chips" role="tablist">
        {(["needs_you", "drafts", "answered"] as Column[]).map((c) => (
          <button key={c} role="tab" aria-selected={col === c} className={"chip" + (col === c ? " on" : "")} onClick={() => setCol(c)} data-testid={`sup-chip-${c}`}>
            {t(lang, `sup.col.${c}` as Key)} {n(c)}
          </button>
        ))}
      </div>
      <p className="mute small sup-hint">{t(lang, "sup.dragHint")}</p>
      <div className="sup-board">{(["needs_you", "drafts", "answered"] as Column[]).map(column)}</div>
      <details className="sup-fold" data-testid="sup-noreply" onDragOver={(e) => { e.preventDefault(); setOver("no_reply"); }} onDrop={(e) => { e.preventDefault(); drop("no_reply", e.dataTransfer.getData("text/plain")); }}>
        <summary>{t(lang, "sup.noReplyLine", { n: n("no_reply"), a: n("needs_you"), b: n("drafts"), c: n("answered"), d: n("no_reply"), total: v.cards.length })}</summary>
        <div className="sup-col" data-on="true">{by("no_reply").map((x) => (
          <BoardCard key={x.id} lang={lang} c={x} answers={v.answers} onMove={(to) => drop(to, x.id)} onDecide={(a, text) => act(supDecide(x.id, a, text, today))}
            onAsk={() => onAsk(`${x.from}: ${x.subject}`)} onApprove={() => act(supApprove(x.id, x.subject))} />
        ))}</div>
      </details>
      <p className="mute small">{t(lang, "sup.alwaysStays")}</p>
      <section className="card sup-answers" data-testid="sup-answers">
        <h3>{t(lang, "sup.answers")}</h3>
        <p className="mute small">{t(lang, "sup.answersSub", { n: TRUST })}</p>
        {v.answers.length === 0 && <p className="mute small">{t(lang, "sup.noAnswers")}</p>}
        {v.answers.map((a) => (
          <div key={a.id} className="sup-ans" data-testid={`sup-ans-${a.id}`}>
            <b dir="auto">{a.name}</b>
            <span className={"chip " + (a.stopped ? "calm" : a.ok >= TRUST ? "ok" : "work")}>
              {a.stopped ? t(lang, "sup.stopped") : a.ok >= TRUST ? t(lang, "sup.trustDone") : t(lang, "sup.trust", { n: a.ok, of: TRUST })}
            </span>
            <span className="grow" />
            <label className="sup-switch"><input type="checkbox" role="switch" checked={a.stopped} onChange={(e) => act(supStop(a.id, e.target.checked))} data-testid={`sup-stop-${a.id}`} /> {t(lang, "sup.stop")}</label>
          </div>
        ))}
      </section>
      <span hidden data-testid="sup-sum">{s.answered + s.drafts + s.always + s.hard + s.no_reply}</span>
    </div>
  );
}

const hideKey = "sa_sup_morning_hidden";
/** DS1: the 08:00 card on the main screen with yesterday's counts and the ones still waiting. No email is sent. */
export function SupportMorning({ lang, onOpen, now = new Date() }: { lang: Lang; onOpen: () => void; now?: Date }) {
  const [v, setV] = useState<SupView | null>(null);
  const [hidden, setHidden] = useState(() => { try { return localStorage.getItem(hideKey) === dayOf(now); } catch { return false; } });
  useEffect(() => { supView(dayOf(now)).then(setV).catch(() => {}); }, []);
  if (!v || hidden || !morningDue(now) || v.summary.counts.emails === 0) return null;
  return <MorningCard lang={lang} v={v} onOpen={onOpen} onHide={() => { try { localStorage.setItem(hideKey, dayOf(now)); } catch { /* private mode */ } setHidden(true); }} />;
}

export function MorningCard({ lang, v, onOpen, onHide }: { lang: Lang; v: SupView; onOpen: () => void; onHide: () => void }) {
  const s = v.summary.counts;
  const rows: [Key, number][] = [["sup.am.answered", s.answered], ["sup.am.drafts", s.drafts], ["sup.am.always", s.always], ["sup.am.hard", s.hard], ["sup.am.no_reply", s.no_reply]];
  return (
    <section className="card sup-am" data-testid="sup-morning">
      <h3>{t(lang, "sup.am.title")}</h3>
      <div className="sup-am-grid">
        {rows.map(([k, n]) => <div key={k}><span className="mute small">{t(lang, k)}</span><b>{n}</b></div>)}
        <div className="total"><span className="mute small">{t(lang, "sup.am.emails")}</span><b>{s.emails}</b></div>
      </div>
      <p className="mute small" data-testid="sup-am-sum">{t(lang, "sup.am.sum", { a: s.answered, b: s.drafts, c: s.always, d: s.hard, e: s.no_reply, total: s.emails })} · {t(lang, "sup.am.noEmail")}</p>
      <div className="sup-acts">
        <b>{t(lang, "sup.am.waiting", { n: v.summary.waiting.length })}</b>
        <span className="grow" />
        <button className="gold" onClick={onOpen} data-testid="sup-am-open">{t(lang, "sup.am.open")}</button>
        <button className="ghost" onClick={onHide}>{t(lang, "sup.am.hide")}</button>
      </div>
    </section>
  );
}
