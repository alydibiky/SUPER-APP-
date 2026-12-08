// The Chat page's side panel (approved prototype mockups/workspace_k2_combined.html, "sideChat"):
// + New chat, Search chats (Ctrl K), then the saved chats, newest first. Moving a chat to the trash
// always asks first, and the file is kept in the trash folder as a backup.
import { useEffect, useRef, useState } from "react";
import { listChats, trashChat, type ChatRow } from "./chat";
import { rowTitle } from "./chatText";
import { t, type Lang } from "./i18n";

export function ChatList({ lang, tick, current, working, onOpen, onNew, organizer, onOrganizer }: {
  lang: Lang; tick: number; current: string | null; working: boolean;
  onOpen: (id: string) => void; onNew: () => void;
  /** U11: the Organizer chat, pinned at the top (true = it is open). */
  organizer?: boolean; onOrganizer?: () => void;
}) {
  const [rows, setRows] = useState<ChatRow[]>([]);
  const [q, setQ] = useState("");
  const [asking, setAsking] = useState<string | null>(null);
  const box = useRef<HTMLInputElement>(null);

  useEffect(() => {
    let alive = true;
    listChats(q).then((r) => { if (alive) setRows(r); }).catch(() => {});
    return () => { alive = false; };
  }, [q, tick]);

  // Ctrl K (or ⌘K) jumps to the search box, as in the prototype.
  useEffect(() => {
    const k = (e: KeyboardEvent) => { if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") { e.preventDefault(); box.current?.focus(); } };
    window.addEventListener("keydown", k);
    return () => window.removeEventListener("keydown", k);
  }, []);

  const trash = async (id: string) => {
    setAsking(null);
    await trashChat(id).catch(() => {});
    setRows(await listChats(q).catch(() => []));
    if (id === current) onNew();
  };

  return (
    <>
      <button className="gold wide" onClick={onNew} disabled={working} data-testid="chat-new">{t(lang, "chat.newPlus")}</button>
      <div className="searchrow">
        <input ref={box} className="search" dir="auto" value={q} onChange={(e) => setQ(e.target.value)} placeholder={t(lang, "chat.search")} aria-label={t(lang, "chat.search")} data-testid="chat-search" />
        <kbd dir="ltr">Ctrl K</kbd>
      </div>
      {onOrganizer && (<>
        <h3>{t(lang, "org.pinned")}</h3>
        <div className={"chatrow" + (organizer ? " on" : "")}>
          <button className="feat grow" aria-current={!!organizer} onClick={onOrganizer} data-testid="chat-organizer">
            <span className="t">📌 {t(lang, "org.title")}</span>
          </button>
        </div>
      </>)}
      <h3>{t(lang, "chat.recent")}</h3>
      {rows.length === 0 && <p className="mute small">{q.trim() ? t(lang, "chat.noMatch", { q: q.trim() }) : t(lang, "chat.none")}</p>}
      <div className="chatlist" data-testid="chat-list">
        {rows.map((r) => (
          <div key={r.id} className={"chatrow" + (r.id === current ? " on" : "")}>
            {asking === r.id ? (
              <div className="trashask small" role="alertdialog">
                <p>{t(lang, "chat.trashAsk", { title: rowTitle(lang, r) })}</p>
                <div className="row">
                  <button className="ghost" onClick={() => trash(r.id)} data-testid="chat-trash-yes">{t(lang, "chat.trashYes")}</button>
                  <button className="ghost" onClick={() => setAsking(null)}>{t(lang, "chat.trashNo")}</button>
                </div>
              </div>
            ) : (
              <>
                <button className="feat grow" dir="auto" aria-current={r.id === current} disabled={working} onClick={() => onOpen(r.id)} title={rowTitle(lang, r)}>
                  <span className="t">{rowTitle(lang, r)}</span>
                </button>
                <button className="bin" aria-label={t(lang, "chat.trash")} title={t(lang, "chat.trash")} disabled={working} onClick={() => setAsking(r.id)}>×</button>
              </>
            )}
          </div>
        ))}
      </div>
    </>
  );
}
