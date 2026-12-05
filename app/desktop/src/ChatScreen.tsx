// The Chat (docs/MAIN_SCREEN.md: "a plain chat like Claude, one centred column"). It only draws:
// the plan, loading, words and timing come from the Rust chat desk; every line from chatText.ts.
import { useEffect, useRef, useState } from "react";
import { clearChat, currentChat, onChat, openChat, sendChat, stopChat, type Source, type WebChoice } from "./chat";
import { apply, askLine, busy, checkedLines, errorLine, fromSaved, loadingLine, metaLine, newTurn, privateLine, shownAnswer, sourceLine, stepLine, webFailedLine, webWhy, type Turn } from "./chatText";
import { localDigits, t, type Lang } from "./i18n";
import { getView } from "./models";
// "engines" (which search sites answered, R1) and "meaning" (paragraphs chosen by meaning, R3) wait for
// Ali's OK on their look (MOCKUPS.md, R7 combined).
const shownSteps = (st: [string, string][] | undefined) => (st ?? []).filter(([k]) => k !== "engines" && k !== "meaning");

/** The web sources under an answer, numbered like the answer cites them ([1], [2]). Links are copied,
 *  never opened inside the app's window (that would leave the app). */
function Sources({ lang, list, at }: { lang: Lang; list: Source[]; at?: string }) {
  const [copied, setCopied] = useState<number | null>(null);
  const copy = (i: number, url: string) => {
    try { navigator.clipboard.writeText(url).then(() => setCopied(i), () => setCopied(null)); } catch { setCopied(null); }
  };
  return (
    <details className="sources small" open data-testid="web-sources">
      <summary className="mute">{t(lang, "web.sources")}</summary>
      <ol>
        {list.map((s, i) => (
          <li key={i}>
            <span className="num">[{localDigits(lang, String(i + 1))}]</span>
            <div className="grow">
              <div dir="auto">{s.title}</div>
              <div className="mute">{sourceLine(lang, s, at)}</div>
              <code className="url" dir="ltr">{s.url}</code>
            </div>
            <button className="ghost" type="button" onClick={() => copy(i, s.url)}>{copied === i ? t(lang, "web.copied") : t(lang, "web.copy")}</button>
          </li>
        ))}
      </ol>
    </details>
  );
}

export function ChatScreen({ lang, first, open, fresh, onOpenModels, onSaved, onWorking }: {
  lang: Lang; first?: { text: string; n: number } | null;
  /** Open a saved chat (from the side list). n changes each time, so the same chat can be reopened. */
  open?: { id: string; n: number } | null;
  /** "+ New chat" pressed in the side list (a counter). */
  fresh?: number;
  onOpenModels: () => void;
  /** Settings → Internet (from the "add your key" card). */
  /** No longer used by the chat (the search needs no key now); kept so App.tsx stays unchanged. */
  onOpenSettings?: () => void;
  /** A turn finished and was saved: the list refreshes and marks the open chat. */
  onSaved?: (current: string | null) => void;
  onWorking?: (busy: boolean) => void;
}) {
  const [turns, setTurns] = useState<Turn[]>([]);
  const [openFailed, setOpenFailed] = useState(false);
  const [draft, setDraft] = useState("");
  const [names, setNames] = useState<Record<string, string>>({});
  const end = useRef<HTMLDivElement>(null);
  const sentFirst = useRef(0);
  const onSavedRef = useRef(onSaved);
  onSavedRef.current = onSaved;

  useEffect(() => {
    getView().then((v) => setNames(Object.fromEntries(v.items.map((x) => [x.id, x.name])))).catch(() => {});
    let off: (() => void) | undefined;
    let alive = true;
    onChat((e) => {
      setTurns((ts) => (ts.length ? [...ts.slice(0, -1), apply(ts[ts.length - 1], e)] : ts));
      if (e.kind === "done") currentChat().then((id) => onSavedRef.current?.(id)).catch(() => {});
    }).then((f) => { if (alive) off = f; else f(); });
    return () => { alive = false; off?.(); };
  }, []);

  useEffect(() => { end.current?.scrollIntoView?.({ block: "end" }); }, [turns]);

  const last = turns[turns.length - 1];
  const working = busy(last);
  useEffect(() => { onWorking?.(working); }, [working, onWorking]);

  // Open a saved chat: its turns come back exactly as they were.
  const opened = useRef(0);
  useEffect(() => {
    if (!open || open.n === opened.current || working) return;
    opened.current = open.n;
    openChat(open.id).then((c) => { setOpenFailed(false); setTurns(c.turns.map(fromSaved)); onSavedRef.current?.(c.id); })
      .catch(() => setOpenFailed(true));
  });

  // + New chat: the old chat stays saved; the next message starts a new one.
  const freshSeen = useRef(fresh ?? 0);
  useEffect(() => {
    if ((fresh ?? 0) === freshSeen.current || working) return;
    freshSeen.current = fresh ?? 0;
    clearChat().catch(() => {});
    setTurns([]);
    setOpenFailed(false);
    onSavedRef.current?.(null);
  });

  const send = (text: string) => {
    if (!text.trim() || working) return;
    setTurns((ts) => [...ts, newTurn(text)]);
    setDraft("");
    sendChat(text).catch(() => setTurns((ts) => [...ts.slice(0, -1), apply(ts[ts.length - 1], { kind: "error", code: "engine", detail: "" })]));
  };

  // Ali answered the web card: the same message runs again with his choice (one turn on screen).
  const choose = (i: number, choice: WebChoice) => {
    if (working || i !== turns.length - 1) return;
    const text = turns[i].user;
    setTurns((ts) => [...ts.slice(0, i), newTurn(text)]);
    sendChat(text, choice).catch(() => setTurns((ts) => [...ts.slice(0, -1), apply(ts[ts.length - 1], { kind: "error", code: "engine", detail: "" })]));
  };

  // A message typed in the box on another screen arrives here (each one once).
  useEffect(() => { if (first && first.n !== sentFirst.current) { sentFirst.current = first.n; send(first.text); } });

  return (
    <div className="chat" data-testid="chat-screen">
      <h1>{t(lang, "chat.title")}</h1>
      {openFailed && <p className="warn small">{t(lang, "chat.openFailed")}</p>}
      <div className="turns">
        {turns.length === 0 && <p className="mute center">{t(lang, "chat.empty")}</p>}
        {turns.map((tn, i) => (
          <div key={i} className="turn">
            <div className="you" dir="auto">{tn.user}</div>
            <div className="ans">
              {tn.loading && <p className="mute small">{loadingLine(lang, tn, names)}</p>}
              {!tn.loading && busy(tn) && !tn.answer && !(tn.web && !tn.web.sources && !tn.web.failed) && <p className="mute small">{t(lang, "chat.thinking")}</p>}
              {tn.understood && tn.understood.text && (
                <p className="small understood" dir="auto" data-testid="understood">💡 {t(lang, "web.understood")} {tn.understood.text}{tn.understood.deep && <span className="mute"> · {t(lang, "web.deep")}</span>}</p>
              )}
              {tn.webAsk && (() => {
                const a = tn.webAsk;
                const live = i === turns.length - 1 && !working;
                const Lines = ({ list }: { list: string[] }) => <ul className="lines">{list.map((q, k) => <li key={k}><span className="sent" dir="auto">{q}</span></li>)}</ul>;
                if (a.private.length) return (
                  <div className="webcard lock" data-testid="web-private">
                    <b>🔒 {privateLine(lang, a.private)}</b>
                    {a.clean.length ? (<>
                      <div className="mute small">{t(lang, "web.withoutQ")}</div>
                      <Lines list={a.clean} />
                    </>) : <div className="mute small">{t(lang, "web.nothingLeft")}</div>}
                    <div className="row wrap">
                      {a.clean.length > 0 && <button className="gold" disabled={!live} onClick={() => choose(i, { kind: "search", queries: a.clean })} data-testid="web-search-clean">{t(lang, "web.searchThis")}</button>}
                      <button className="ghost" disabled={!live} onClick={() => choose(i, { kind: "no_web" })} data-testid="web-no">{t(lang, "web.dontSearch")}</button>
                    </div>
                  </div>
                );
                return (
                  <div className="webcard" data-testid="web-ask">
                    <b>🌐 {t(lang, "web.needs")}</b>
                    <div className="small">{webWhy(lang, a.reason)}</div>
                    <div className="mute small">{t(lang, "web.onlyThese")}</div>
                    <Lines list={a.queries} />
                    <div className="row wrap">
                      <button className="gold" disabled={!live} onClick={() => choose(i, { kind: "search", queries: a.queries })} data-testid="web-search">{t(lang, "web.search")}</button>
                      <button className="ghost" disabled={!live} onClick={() => choose(i, { kind: "no_web" })} data-testid="web-no">{t(lang, "web.noWeb")}</button>
                    </div>
                  </div>
                );
              })()}
              {tn.web && !tn.web.sources && !tn.web.failed && busy(tn) && (
                <div className="webcard" data-testid="web-searching">
                  <div className="row wrap"><b>🌐 {t(lang, "web.searching")}</b><button className="ghost" onClick={() => stopChat()}>{t(lang, "chat.stop")}</button></div>
                  <ul className="steps" aria-live="polite">{shownSteps(tn.web.steps).map(([k, d], j) => <li key={j} dir="auto">{stepLine(lang, k, d)}</li>)}</ul>
                </div>
              )}
              {tn.web?.sources && shownSteps(tn.web.steps).length > 0 && (
                <details className="small"><summary className="mute">{t(lang, "web.stepsDone", { n: localDigits(lang, String(shownSteps(tn.web.steps).length)) })}</summary>
                  <ul className="steps">{shownSteps(tn.web.steps).map(([k, d], j) => <li key={j} dir="auto">{stepLine(lang, k, d)}</li>)}</ul>
                </details>
              )}
              {tn.web?.failed && <p className="warn small" data-testid="web-failed">⚠ {webFailedLine(lang, tn.web.failed)}</p>}
              {tn.thinking && <details className="small"><summary className="mute">{t(lang, "chat.showThinking")}</summary><p dir="auto" className="pre mute">{tn.thinking}</p></details>}
              {tn.answer && <p dir="auto" className={"pre" + (tn.why?.startsWith("tool") ? " result" : "")}>{shownAnswer(lang, tn)}{busy(tn) && <span className="caret" />}</p>}
              {tn.web?.checked && tn.web.checked.length > 0 && tn.done && (() => {
                const c = checkedLines(lang, tn.web.checked);
                return (<div className="small" data-testid="web-checked">
                  {c.ok && <p className="ok">✓ {c.ok}</p>}
                  {c.unsure && <p className="warn">⚠ {c.unsure}</p>}
                </div>);
              })()}
              {tn.web?.sources && tn.web.sources.length > 0 && <Sources lang={lang} list={tn.web.sources} at={tn.web.at} />}
              {tn.ask && <p className="warn">{askLine(lang, tn.ask.code, tn.ask.detail)}</p>}
              {tn.error && (
                <p className="warn small">{errorLine(lang, tn.error.code)}{" "}
                  {["nothing_downloaded", "nothing_fits", "manual_too_big"].includes(tn.error.code) && <button className="ghost" onClick={onOpenModels}>{t(lang, "chat.openModels")}</button>}
                </p>
              )}
              <p className="mute small" data-testid="chat-meta">{metaLine(lang, tn, names)}</p>
            </div>
          </div>
        ))}
        <div ref={end} />
      </div>
      <form className="composer" onSubmit={(e) => { e.preventDefault(); send(draft); }}>
        <textarea dir="auto" rows={2} value={draft} placeholder={t(lang, "chat.placeholder")} aria-label={t(lang, "chat.placeholder")}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => { if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) { e.preventDefault(); send(draft); } }} data-testid="chat-input" />
        {working
          ? <button type="button" className="ghost" onClick={() => stopChat()} data-testid="chat-stop">{t(lang, "chat.stop")}</button>
          : <button type="submit" className="gold" disabled={!draft.trim()} data-testid="chat-send">{t(lang, "chat.send")}</button>}
      </form>
    </div>
  );
}
