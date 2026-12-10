// Settings → Attune link (AT-U1…AT-U6): the paired devices (remove with one tap), the stop switch, each rule, and the
// ask cards ("Send to Attune? 1 of 4") with their numbers. Rust decides and checks; this screen shows and passes presses.
import { useEffect, useState } from "react";
import { addsUp, atAnswer, atRules, atView, money, onAtChanged, piastres, qState, type Ask, type AtQuestion, type AtView, type BudgetBody, type MoneyRule, type Rules, type TaskRule } from "./attune";
import { phoneRemove, phoneView, type PhoneView } from "./phone";
import { t, type Key, type Lang } from "./i18n";

export function AskCard({ lang, a, i, n, onAnswer }: { lang: Lang; a: Ask; i: number; n: number; onAnswer: (yes: boolean, photo: boolean) => void }) {
  const [photo, setPhoto] = useState(false);
  const b = a.msg.body as Record<string, string>;
  const budget = a.msg.kind === "budget" ? (a.msg.body as unknown as BudgetBody) : null;
  if (budget && !addsUp(budget)) return <p className="warn small" data-testid="at-bad">⚠ {t(lang, "at.badSums")}</p>;
  return (
    <div className="at-ask" data-testid={`at-ask-${a.msg.id}`}>
      <div className="row"><b>{t(lang, "at.askTitle")}</b><span className="grow" /><span className="mute small">{t(lang, "at.askOf", { i, n })}</span></div>
      {a.msg.kind === "receipt" && <>
        <p dir="auto">{t(lang, "at.receipt", { label: b.label, amount: money(piastres(b.amount)), budget: b.budget })}</p>
        {a.photo && <label className="at-photo"><input type="checkbox" checked={photo} onChange={(e) => setPhoto(e.target.checked)} data-testid="at-photo" /> {t(lang, "at.photoToo")}</label>}
        {!photo && <p className="mute small">{t(lang, "at.photoStays")}</p>}
      </>}
      {budget && (
        <table className="at-budget" data-testid="at-budget">
          <tbody>
            <tr><th dir="auto">{t(lang, "at.budget", { name: budget.name })}</th><td>{money(piastres(budget.total))} EGP</td></tr>
            <tr><th>{t(lang, "at.spentBefore")}</th><td>{money(piastres(budget.spent_before))}</td></tr>
            {budget.receipts.map((r, k) => <tr key={k}><th dir="auto">+ {r.label}</th><td>{money(piastres(r.amount))}</td></tr>)}
            <tr className="sum"><th>{t(lang, "at.spentNowLeft")}</th><td>{money(piastres(budget.spent_now))} · {money(piastres(budget.left))}</td></tr>
          </tbody>
        </table>
      )}
      <div className="row wrap">
        <button className="gold" onClick={() => onAnswer(true, photo)} data-testid="at-send">{t(lang, "at.send")}</button>
        <button className="ghost" onClick={() => onAnswer(false, false)} data-testid="at-notnow">{t(lang, "at.notNow")}</button>
      </div>
    </div>
  );
}

/** The questions Attune asked the laptop's model, newest first, with a count. */
export function AttuneQuestions({ lang, qs, answered, waiting }: { lang: Lang; qs: AtQuestion[]; answered: number; waiting: number }) {
  return (
    <div className="at-qs" data-testid="at-questions">
      <h3>{t(lang, "at.q.title", { n: answered })}{waiting > 0 && <span className="chip work" style={{ marginInlineStart: 8 }}>{t(lang, "at.q.count", { n: waiting })}</span>}</h3>
      <p className="mute small">{t(lang, "at.q.how")}</p>
      {qs.length === 0 && <p className="mute small">{t(lang, "at.q.none")}</p>}
      {qs.map((q) => {
        const k = qState(q);
        return (
          <div className="at-q" key={q.id} data-testid={`at-q-${q.id}`} data-state={q.state}>
            <div className="row"><b dir="auto">{q.question}</b><span className="grow" /><span className={"chip " + (k === "at.q.answered" ? "ok" : k === "at.q.failed" ? "warn" : "work")}>{t(lang, k)}</span></div>
            {q.answer && <p dir="auto" className="mute small">{q.answer}</p>}
          </div>
        );
      })}
    </div>
  );
}

export function AttuneSection({ lang }: { lang: Lang }) {
  const [v, setV] = useState<AtView | null>(null);
  const [ph, setPh] = useState<PhoneView | null>(null);
  const [note, setNote] = useState("");
  useEffect(() => {
    atView().then(setV).catch(() => {}); phoneView().then(setPh).catch(() => {});
    const off = onAtChanged(() => { atView().then(setV).catch(() => {}); });
    return () => { off.then((f) => f()); };
  }, []);
  if (!v) return null;
  const act = (p: Promise<AtView>) => p.then((x) => { setV(x); setNote(""); }).catch((e) => setNote(String(e) === "link_off" ? t(lang, "at.err.link_off") : String(e)));
  const set = (r: Partial<Rules>) => act(atRules({ ...v.rules, ...r }));
  const a = v.asks[0];
  return (
    <section className="card attune" aria-labelledby="set-attune" data-testid="set-attune">
      <h2 id="set-attune">{t(lang, "at.title")}</h2>
      <p className="mute small">{t(lang, "at.how")}</p>
      {(ph?.devices ?? []).length === 0 ? <p className="mute small">{t(lang, "at.noDevice")}</p> : ph!.devices.map((d) => (
        <div className="row wrap at-dev" key={d.id} data-testid="at-device">
          <b dir="auto">{t(lang, "at.device", { name: d.name })}</b><span className="chip ok">{t(lang, "at.locked")}</span><span className="grow" />
          <button className="ghost" onClick={() => phoneRemove(d.id).then(setPh).catch(() => {})} data-testid={`at-remove-${d.id}`}>{t(lang, "at.remove")}</button>
        </div>
      ))}
      <div className="row wrap"><span>{t(lang, "at.public")}</span><span className="chip calm">{t(lang, "at.publicOff")}</span><span className="mute small">{t(lang, "at.onlyYou")}</span></div>
      <label className="row at-on"><input type="checkbox" role="switch" checked={v.rules.on} onChange={(e) => set({ on: e.target.checked })} data-testid="at-on" /> <b>{t(lang, "at.on")}</b></label>
      {!v.rules.on && <p className="warn small" role="status" data-testid="at-stopped">{t(lang, "at.stopped")}</p>}
      <h3>{t(lang, "at.rules")}</h3>
      <div className="at-rules">
        <label>{t(lang, "at.rule.tasks", { n: v.counts.tasks })}
          <select value={v.rules.tasks} onChange={(e) => set({ tasks: e.target.value as TaskRule })} data-testid="at-rule-tasks">
            {(["by_themselves", "ask", "off"] as TaskRule[]).map((r) => <option key={r} value={r}>{t(lang, `at.r.${r}` as Key)}</option>)}
          </select></label>
        {(["budgets", "receipts"] as const).map((k) => (
          <label key={k}>{t(lang, `at.rule.${k}` as Key, { n: v.counts[k] })}
            <select value={v.rules[k]} onChange={(e) => set({ [k]: e.target.value as MoneyRule })} data-testid={`at-rule-${k}`}>
              {(["ask", "off"] as MoneyRule[]).map((r) => <option key={r} value={r}>{t(lang, `at.r.${r}` as Key)}</option>)}
            </select></label>
        ))}
      </div>
      <p className="mute small">{t(lang, "at.moneyAsks")}</p>
      {note && <p className="warn small" role="status">{note}</p>}
      {a ? <AskCard key={a.msg.id} lang={lang} a={a} i={1} n={v.asks.length} onAnswer={(yes, photo) => act(atAnswer(a.msg.id, yes, photo))} /> : <p className="mute small" data-testid="at-none">{t(lang, "at.noAsks")}</p>}
      <p className="mute small" data-testid="at-waiting">{t(lang, "at.waiting", { n: v.ready, d: v.delivered })}</p>
      <AttuneQuestions lang={lang} qs={v.questions ?? []} answered={v.answered ?? 0} waiting={v.waiting ?? 0} />
    </section>
  );
}
