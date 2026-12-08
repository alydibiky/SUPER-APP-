// The small ask box (Ali's Q1, OK S1–S9): its own window, opened over any program with Ctrl+Alt+Space.
// Enter asks; the answer appears in the box (same models and checks as the app). Esc, the same keys again, or a
// click outside hides it. "Open in the app" continues the question as a normal chat. It never reads what was
// copied or what is on the screen (S8).
import { useEffect, useRef, useState } from "react";
import { inTauri } from "./engine";
import { errorLine } from "./chatText";
import { askHide, askOpenInApp, askSend, exampleAsk, onAsk, onAskOpen, shortcutView } from "./shortcut";
import { t, type Lang } from "./i18n";

export function AskBox({ lang = "en" as Lang }: { lang?: Lang }) {
  const example = !inTauri() && new URLSearchParams(location.search).get("ask") === "example";
  const [text, setText] = useState(example ? exampleAsk().q : "");
  const [asked, setAsked] = useState(example ? exampleAsk().q : "");
  const [answer, setAnswer] = useState(example ? exampleAsk().a : "");
  const [err, setErr] = useState("");
  const [busy, setBusy] = useState(false);
  const [chat, setChat] = useState<string | null>(example ? "example" : null);
  const [keys, setKeys] = useState("Ctrl+Alt+Space");
  const input = useRef<HTMLTextAreaElement>(null);

  // the same light / dark as the app (its choice is kept in this computer's storage)
  useEffect(() => {
    try { const th = localStorage.getItem("sa_theme"); if (th === "light" || th === "dark") document.documentElement.dataset.theme = th; } catch { /* the system's look */ }
  }, []);
  useEffect(() => {
    shortcutView().then((v) => setKeys(v.keys)).catch(() => {});
    let offs: (() => void)[] = [];
    let alive = true;
    const keep = (p: Promise<() => void>) => p.then((f) => { if (alive) offs.push(f); else f(); });
    keep(onAsk((e) => {
      if (e.kind === "token") setAnswer((a) => a + e.text);
      if (e.kind === "error") setErr(errorLine(lang, e.code));
    }));
    // opened again: ready to type (the last answer stays until a new question)
    keep(onAskOpen(() => { shortcutView().then((v) => setKeys(v.keys)).catch(() => {}); input.current?.focus(); input.current?.select(); }));
    input.current?.focus();
    return () => { alive = false; offs.forEach((f) => f()); offs = []; };
  }, [lang]);

  const send = () => {
    const q = text.trim();
    if (!q || busy) return;
    setAsked(q); setAnswer(""); setErr(""); setBusy(true); setText("");
    askSend(q).then((id) => { if (id) setChat(id); }).catch(() => setErr(errorLine(lang, "engine"))).finally(() => setBusy(false));
  };

  return (
    <div className="askbox" data-testid="askbox" onKeyDown={(e) => { if (e.key === "Escape") { e.preventDefault(); askHide(); } }}>
      {example && <p className="askbox-note">{t(lang, "ask.example")}</p>}
      <textarea ref={input} className="askbox-in" dir="auto" rows={2} value={text} placeholder={t(lang, "ask.placeholder")} aria-label={t(lang, "ask.placeholder")}
        data-testid="askbox-in" onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => { if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) { e.preventDefault(); send(); } }} />
      {(asked || busy) && (
        <div className="askbox-out" data-testid="askbox-out" aria-live="polite">
          {asked && <p className="askbox-q" dir="auto">{asked}</p>}
          {answer ? <p className="askbox-a" dir="auto">{answer}</p> : busy && !err ? <p className="askbox-wait">{t(lang, "ask.working")}</p> : null}
          {err && <p className="askbox-err" role="alert">{err}</p>}
        </div>
      )}
      <div className="askbox-ft">
        <span className="askbox-keys">{t(lang, "ask.keys", { keys })}</span>
        <button className="ghost" disabled={!chat || busy} onClick={() => askOpenInApp()} data-testid="askbox-open">{t(lang, "ask.open")}</button>
      </div>
    </div>
  );
}
