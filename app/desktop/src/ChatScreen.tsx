// The Chat (docs/MAIN_SCREEN.md: "a plain chat like Claude, one centred column"). It only draws:
// the plan, loading, words and timing come from the Rust chat desk; every line from chatText.ts.
import { useEffect, useRef, useState } from "react";
import { clearChat, onChat, sendChat, stopChat } from "./chat";
import { apply, askLine, busy, errorLine, loadingLine, metaLine, newTurn, shownAnswer, type Turn } from "./chatText";
import { t, type Lang } from "./i18n";
import { getView } from "./models";

export function ChatScreen({ lang, first, onOpenModels }: { lang: Lang; first?: { text: string; n: number } | null; onOpenModels: () => void }) {
  const [turns, setTurns] = useState<Turn[]>([]);
  const [draft, setDraft] = useState("");
  const [names, setNames] = useState<Record<string, string>>({});
  const end = useRef<HTMLDivElement>(null);
  const sentFirst = useRef(0);

  useEffect(() => {
    getView().then((v) => setNames(Object.fromEntries(v.items.map((x) => [x.id, x.name])))).catch(() => {});
    let off: (() => void) | undefined;
    let alive = true;
    onChat((e) => setTurns((ts) => (ts.length ? [...ts.slice(0, -1), apply(ts[ts.length - 1], e)] : ts))).then((f) => { if (alive) off = f; else f(); });
    return () => { alive = false; off?.(); };
  }, []);

  useEffect(() => { end.current?.scrollIntoView?.({ block: "end" }); }, [turns]);

  const last = turns[turns.length - 1];
  const working = busy(last);

  const send = (text: string) => {
    if (!text.trim() || working) return;
    setTurns((ts) => [...ts, newTurn(text)]);
    setDraft("");
    sendChat(text).catch(() => setTurns((ts) => [...ts.slice(0, -1), apply(ts[ts.length - 1], { kind: "error", code: "engine", detail: "" })]));
  };

  // A message typed in the box on another screen arrives here (each one once).
  useEffect(() => { if (first && first.n !== sentFirst.current) { sentFirst.current = first.n; send(first.text); } });

  return (
    <div className="chat" data-testid="chat-screen">
      <div className="row">
        <h1 className="grow">{t(lang, "chat.title")}</h1>
        <button className="ghost" disabled={working || turns.length === 0} onClick={() => { clearChat(); setTurns([]); }}>{t(lang, "chat.new")}</button>
      </div>
      <div className="turns">
        {turns.length === 0 && <p className="mute center">{t(lang, "chat.empty")}</p>}
        {turns.map((tn, i) => (
          <div key={i} className="turn">
            <div className="you" dir="auto">{tn.user}</div>
            <div className="ans">
              {tn.loading && <p className="mute small">{loadingLine(lang, tn, names)}</p>}
              {!tn.loading && busy(tn) && !tn.answer && <p className="mute small">{t(lang, "chat.thinking")}</p>}
              {tn.thinking && <details className="small"><summary className="mute">{t(lang, "chat.showThinking")}</summary><p dir="auto" className="pre mute">{tn.thinking}</p></details>}
              {tn.answer && <p dir="auto" className={"pre" + (tn.why?.startsWith("tool") ? " result" : "")}>{shownAnswer(lang, tn)}{busy(tn) && <span className="caret" />}</p>}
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
