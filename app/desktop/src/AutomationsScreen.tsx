// Automations (Ali's OK AU-U1–U5, mockups/studio_learn_auto_combined.html): each automation is a column of blocks
// (When → steps); risky steps (send, pay, delete, install, post) are gold and say "asks you first" (AU-U1). Say it →
// the AI writes the rule → code checks it and shows a dry run with real dates before it can be switched on (AU-U2).
// Risky steps ask each time (AU-U3) unless "Do everything without asking me" is on (Settings, or per automation;
// asked twice, AU-U4). Each automation shows its runs step by step with one Undo (AU-U5).
import { useEffect, useState } from "react";
import { TasksBoard } from "./TasksBoard";
import { t, type Lang } from "./i18n";
import { autoAnswer, autoAsk, autoFolders, autoDelete, autoDry, autoRun, autoSave, autoSelf, autoSwitch, autoUndo, autoView, RISKY, ruleMessages, type Automation, type Dry, type Rule, type State } from "./auto";
import { firstJson } from "./learn";

function whenText(lang: Lang, r: Rule): string {
  const w = r.when as Record<string, unknown>;
  const list = (k: string) => ((w[k] as string[] | undefined) ?? []).join(" / ");
  if (w.on === "email") return t(lang, "au.w.email", { from: list("from_has") || "—", subj: list("subject_has") || "—" });
  if (w.on === "file") return t(lang, "au.w.file", { name: list("name_has") || "—" });
  return t(lang, "au.w.time", { every: String(w.every ?? "").replace(/_/g, " "), at: String(w.at ?? "") });
}
function stepText(s: Rule["do"][number]): string {
  const v = Object.entries(s).filter(([k]) => k !== "step" && k !== "asks_ali").map(([, x]) => (Array.isArray(x) ? x.join(", ") : String(x))).join(" · ");
  return `${s.step.replace(/_/g, " ")}${v ? ": " + v : ""}`;
}

/** Asks twice before a big change (AU-U4). */
function Twice({ lang, what, onYes, onNo }: { lang: Lang; what: string; onYes: () => void; onNo: () => void }) {
  const [n, setN] = useState(1);
  return (
    <div className="card warn" role="alertdialog" data-testid="au-twice">
      <b>{t(lang, n === 1 ? "au.sure1" : "au.sure2", { what })}</b>
      <div className="row wrap"><button className="danger" onClick={() => (n === 1 ? setN(2) : onYes())} data-testid="au-yes">{t(lang, n === 1 ? "au.yes1" : "au.yes2")}</button><button className="ghost" onClick={onNo}>{t(lang, "au.cancel")}</button></div>
    </div>
  );
}

export function AutoAllSwitch({ lang, st, onChange }: { lang: Lang; st: State | null; onChange: (on: boolean) => Promise<void> }) {
  const [asking, setAsking] = useState(false);
  if (!st) return null;
  return (
    <div className="au-all" data-testid="au-all">
      <label className="small"><input type="checkbox" checked={st.auto_all} onChange={(e) => { if (e.target.checked) setAsking(true); else void onChange(false); }} data-testid="au-all-box" /> <b>{t(lang, "au.allLabel")}</b></label>
      <p className="small mute">{t(lang, "au.allHint")}</p>
      {asking && <Twice lang={lang} what={t(lang, "au.allLabel")} onYes={() => { setAsking(false); void onChange(true); }} onNo={() => setAsking(false)} />}
    </div>
  );
}

function Card({ lang, a, onState, onMsg }: { lang: Lang; a: Automation; onState: (s: State) => void; onMsg: (m: string) => void }) {
  const [askSelf, setAskSelf] = useState(false);
  const [del, setDel] = useState(false);
  return (
    <article className="au-card card" data-testid={"au-card-" + a.id}>
      <div className="row"><b>{a.rule.name}</b><span className="grow" />
        <label className="small"><input type="checkbox" checked={a.on} onChange={async (e) => onState((await autoSwitch(a.id, e.target.checked)).state)} data-testid={"au-on-" + a.id} /> {t(lang, a.on ? "au.on" : "au.off")}</label></div>
      <ol className="au-blocks">
        <li className="au-block when">⚡ {whenText(lang, a.rule)}</li>
        {a.rule.do.map((s, i) => <li key={i} className={"au-block" + (RISKY.includes(s.step) ? " risky" : "")}>{stepText(s)}{RISKY.includes(s.step) && <small> · {t(lang, a.auto ? "au.byItself" : "au.asksFirst")}</small>}</li>)}
      </ol>
      <div className="row wrap">
        <button className="ghost mini" onClick={async () => { const r = await autoRun(a.id); onState(r.state); }} data-testid={"au-run-" + a.id}>▶ {t(lang, "au.runNow")}</button>
        <label className="small"><input type="checkbox" checked={a.auto} onChange={async (e) => { if (e.target.checked) setAskSelf(true); else onState((await autoSelf(a.id, false)).state); }} data-testid={"au-self-" + a.id} /> {t(lang, "au.selfLabel")}</label>
        <span className="grow" /><button className="ghost mini danger" onClick={() => setDel(true)} data-testid={"au-del-" + a.id}>{t(lang, "au.delete")}</button>
      </div>
      {askSelf && <Twice lang={lang} what={a.rule.name} onYes={async () => { setAskSelf(false); onState((await autoSelf(a.id, true)).state); }} onNo={() => setAskSelf(false)} />}
      {del && <div className="card warn" role="alertdialog"><span>{t(lang, "au.delAsk", { n: a.rule.name })}</span><div className="row wrap"><button className="danger" onClick={async () => onState((await autoDelete(a.id)).state)} data-testid="au-delyes">{t(lang, "au.delYes")}</button><button className="ghost" onClick={() => setDel(false)}>{t(lang, "au.cancel")}</button></div></div>}
      {a.runs.length > 0 && (
        <details className="au-runs" open data-testid={"au-runs-" + a.id}>
          <summary className="small">{t(lang, "au.lastRuns", { n: a.runs.length })}</summary>
          {a.runs.slice(0, 5).map((r) => (
            <div key={r.id} className="au-run">
              <p className="small mute">{r.event}</p>
              <ul>{r.steps.map((s) => (
                <li key={s.n} className={"au-step s-" + s.state.replace(/[^a-z]+/g, "-")}>
                  <span>{s.state === "done" ? "✓" : s.state === "undone" ? "↶" : s.state === "asks" ? "?" : s.state === "to_send" ? "…" : "–"} {s.line}</span>
                  {s.state === "asks" && <span className="row"><button className="gold mini" onClick={async () => { const x = await autoAnswer(a.id, r.id, s.n, true); onState(x.state); if (x.step === "not connected") onMsg(t(lang, "au.notConnected")); }} data-testid={"au-yesstep-" + s.n}>{t(lang, "au.yesDo")}</button><button className="ghost mini" onClick={async () => onState((await autoAnswer(a.id, r.id, s.n, false)).state)}>{t(lang, "au.no")}</button></span>}
                  {s.state === "not connected" && <small className="mute"> · {t(lang, "au.notConnectedShort")}</small>}
                  {s.state === "needs text" && <small className="warn"> · {t(lang, "au.needsText")}</small>}
                  {s.state.startsWith("not sent") && <small className="warn"> · {s.state}</small>}
                </li>))}</ul>
              {r.steps.some((s) => s.state === "done") && <button className="ghost mini" onClick={async () => { const u = await autoUndo(a.id, r.id); onState(u.state); onMsg(u.lines.join(" · ")); }} data-testid={"au-undo-" + r.id}>↶ {t(lang, "au.undo")}</button>}
            </div>
          ))}
        </details>
      )}
    </article>
  );
}

/** AE2: the folders watched for new files (a file already there when the folder is added doesn't count). */
function Folders({ lang, st, onState, onMsg }: { lang: Lang; st: State; onState: (s: State) => void; onMsg: (m: string) => void }) {
  const [p, setP] = useState("");
  const add = async (path: string) => { try { onState((await autoFolders(path, true)).state); setP(""); } catch (e) { onMsg(String(e) === "not_a_folder" ? t(lang, "au.notFolder") : String(e)); } };
  return (
    <div className="card au-folders" data-testid="au-folders">
      <b>{t(lang, "au.foldersTitle")}</b>
      <p className="small mute">{t(lang, "au.foldersHint")}</p>
      {(st.folders ?? []).map((f) => <div key={f} className="row"><span className="mono small" dir="ltr">📁 {f}</span><span className="grow" /><button className="ghost mini" onClick={async () => onState((await autoFolders(f, false)).state)}>{t(lang, "au.stopWatching")}</button></div>)}
      <div className="st-say"><input value={p} onChange={(e) => setP(e.target.value)} placeholder="C:\\Users\\Ali\\Downloads" aria-label={t(lang, "au.foldersTitle")} dir="ltr" data-testid="au-folder" />
        <button className="ghost" disabled={!p.trim()} onClick={() => void add(p.trim())} data-testid="au-folder-add">{t(lang, "au.watch")}</button></div>
    </div>
  );
}

export function AutomationsScreen({ lang, onOpenChat, onChat }: { lang: Lang; onOpenChat?: (id: string) => void; onChat?: (text: string) => void }) {
  const [st, setSt] = useState<State | null>(null);
  const [say, setSay] = useState("");
  const [busy, setBusy] = useState(false);
  const [draft, setDraft] = useState<{ rule: Rule; dry: Dry } | null>(null);
  const [msg, setMsg] = useState("");
  useEffect(() => { autoView().then((v) => setSt(v.state)).catch((e) => setMsg(String(e))); }, []);

  const write = async () => {
    if (!say.trim()) return;
    setBusy(true); setDraft(null); setMsg("");
    let last: { answer: string; problems: string[] } | undefined;
    try {
      for (let i = 0; i < 3; i++) {
        const answer = await autoAsk(ruleMessages(say, last));
        const rule = firstJson(answer) as Rule | null;
        const dry = rule ? await autoDry(rule) : { problems: ["the_answer_was_not_a_rule"], lines: [] };
        if (rule && !dry.problems.length) { setDraft({ rule, dry }); return; }
        last = { answer, problems: dry.problems };
      }
      setMsg(t(lang, "au.failed", { why: last?.problems.slice(0, 3).join("; ") ?? "" }));
    } catch (e) { setMsg(String(e)); } finally { setBusy(false); }
  };

  return (
    <div className="autos" data-testid="autos">
      <div className="row wrap"><h1>{t(lang, "au.title")}</h1><span className="grow" />{st?.auto_all && <span className="chip warnchip" data-testid="au-allon">{t(lang, "au.allOn")}</span>}</div>
      <TasksBoard lang={lang} onOpenChat={onOpenChat} onChat={onChat} />
      <div className="st-say">
        <input value={say} onChange={(e) => setSay(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") void write(); }} placeholder={t(lang, "au.sayHint")} aria-label={t(lang, "au.sayHint")} dir="auto" data-testid="au-say" />
        <button className="gold" disabled={busy || !say.trim()} onClick={() => void write()} data-testid="au-write">{t(lang, busy ? "au.writing" : "au.write")}</button>
      </div>
      {msg && <p className="small cn-note" role="status" data-testid="au-msg">{msg}</p>}
      {draft && (
        <div className="card au-dry" data-testid="au-dry">
          <b>{t(lang, "au.dryTitle")}</b>
          <ol className="au-blocks">
            <li className="au-block when">⚡ {whenText(lang, draft.rule)}</li>
            {draft.rule.do.map((s, i) => <li key={i} className={"au-block" + (RISKY.includes(s.step) ? " risky" : "")}>{stepText(s)}{RISKY.includes(s.step) && <small> · {t(lang, "au.asksFirst")}</small>}</li>)}
          </ol>
          <p className="small"><b>{t(lang, "au.example")}</b> {draft.dry.event}</p>
          <ul className="au-drylines" data-testid="au-drylines">{draft.dry.lines.map((l) => <li key={l} className="small">{l}</li>)}</ul>
          <div className="row wrap"><button className="gold" onClick={async () => { const r = await autoSave(draft.rule); setSt(r.state); setDraft(null); setSay(""); setMsg(t(lang, "au.saved")); }} data-testid="au-save">{t(lang, "au.save")}</button><button className="ghost" onClick={() => setDraft(null)}>{t(lang, "au.cancel")}</button></div>
        </div>
      )}
      <div className="au-list">
        {st?.automations.map((a) => <Card key={a.id} lang={lang} a={a} onState={setSt} onMsg={setMsg} />)}
        {st && st.automations.length === 0 && !draft && <p className="mute small">{t(lang, "au.none")}</p>}
      </div>
      {st && <Folders lang={lang} st={st} onState={setSt} onMsg={setMsg} />}
      {st && (st.reminders.length > 0 || st.board.length > 0) && (
        <div className="card small" data-testid="au-made"><b>{t(lang, "au.made")}</b>
          {st.board.map((b, i) => <div key={"b" + i}>📋 {b.board}: {b.title}</div>)}
          {st.reminders.map((r, i) => <div key={"r" + i}>⏰ {new Date(r.at).toLocaleString("en-GB", { timeZone: "Africa/Cairo", weekday: "short", day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" })}: {r.text}</div>)}
        </div>
      )}
    </div>
  );
}
