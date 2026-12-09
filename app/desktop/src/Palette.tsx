// The command bar (Ctrl K from any screen; approved mock-up ".pal"). Arrow keys choose, Enter opens; Enter on
// words that are an order carries it out; with nothing found, Enter asks the Chat. Esc or a click outside closes.
import { useEffect, useRef, useState } from "react";
import { listChats, type ChatRow } from "./chat";
import { t, type Lang } from "./i18n";
import { filter, items } from "./paletteItems";
import type { Go } from "./organizer";

export function Palette({ lang, onClose, onGo, onText }: {
  lang: Lang; onClose: () => void; onGo: (g: Go) => void;
  /** Enter on words that match nothing: an order is carried out, anything else goes to the Chat. */
  onText: (text: string) => void;
}) {
  const [q, setQ] = useState("");
  const [chats, setChats] = useState<ChatRow[]>([]);
  const [at, setAt] = useState(0);
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => { input.current?.focus(); listChats("").then(setChats).catch(() => {}); }, []);
  const res = filter(q, items(chats, (k) => t(lang, k))).slice(0, 30);
  useEffect(() => setAt(0), [q]);

  const choose = (i: number) => {
    const it = res[i];
    if (it) onGo(it.go); else if (q.trim()) onText(q); // "open models", "move chat … to Study", or a question
  };
  const key = (e: React.KeyboardEvent) => {
    if (e.key === "Escape") { e.preventDefault(); onClose(); }
    else if (e.key === "ArrowDown") { e.preventDefault(); setAt((a) => Math.min(a + 1, Math.max(res.length - 1, 0))); }
    else if (e.key === "ArrowUp") { e.preventDefault(); setAt((a) => Math.max(a - 1, 0)); }
    else if (e.key === "Enter") { e.preventDefault(); choose(at); }
  };
  const group = { screen: t(lang, "pal.screen"), project: t(lang, "pal.project"), chat: t(lang, "pal.chat") };
  return (
    <div className="pal" onMouseDown={(e) => { if (e.target === e.currentTarget) onClose(); }} data-testid="palette">
      <div role="dialog" aria-label={t(lang, "pal.title")}>
        <input ref={input} dir="auto" value={q} onChange={(e) => setQ(e.target.value)} onKeyDown={key} placeholder={t(lang, "pal.placeholder")} aria-label={t(lang, "pal.placeholder")} data-testid="pal-input" />
        <div className="res" role="listbox">
          {res.map((it, i) => (
            <button key={it.id} role="option" aria-selected={i === at} className={"row" + (i === at ? " on" : "")} onMouseEnter={() => setAt(i)} onClick={() => choose(i)} dir="auto">
              <span className="t">{it.title || t(lang, "chat.new")}</span><small>{group[it.group]}</small>
            </button>
          ))}
          {res.length === 0 && <div className="row mute" data-testid="pal-none">{q.trim() ? t(lang, "pal.ask", { q: q.trim() }) : ""}</div>}
        </div>
        <p className="mute small hint">{t(lang, "pal.hint")}</p>
      </div>
    </div>
  );
}
