// The Organizer chat (approved mock-up workspace_k2_combined.html, "c0"): Ali's words on the right, then one
// line per thing done ("✓ Moved … → Study" with Open). Delete asks with two buttons. Not an order → offer the Chat.
import { useEffect, useRef, useState } from "react";
import { listChats } from "./chat";
import { t, type Key, type Lang } from "./i18n";
import { understand } from "./orders";
import { addEntry, loadLog, realDeps, run, setLine, trashNow, withChat, type Entry, type Go, type Line } from "./organizer";

export function OrganizerScreen({ lang, tick, engine, onGo, onToChat, onChanged }: {
  lang: Lang; tick: number; engine: string;
  onGo: (g: Go) => void; onToChat: (text: string) => void; onChanged: () => void;
}) {
  const [log, setLog] = useState<Entry[]>(loadLog);
  const [draft, setDraft] = useState("");
  const end = useRef<HTMLDivElement>(null);
  useEffect(() => { setLog(loadLog()); }, [tick]);
  useEffect(() => { end.current?.scrollIntoView?.({ block: "end" }); }, [log.length]);

  const words = (l: Line) => t(lang, l.key, { ...(l.p ?? {}), ...(l.what ? { what: t(lang, l.what) } : {}) });

  const order = async (text: string) => {
    if (!text.trim()) return;
    setDraft("");
    const o = understand(text, await listChats("").catch(() => []));
    const lines: Line[] = o ? (await run(o, realDeps(engine))).lines : [{ kind: "info", key: "org.notOrder", send: text }];
    setLog(addEntry({ said: text, at: Date.now(), lines }));
    onChanged();
  };

  const answer = async (e: Entry, i: number, l: Line, yes: boolean) => {
    const title = String(l.p?.title ?? "");
    setLog(setLine(e.at, i, { ...l, answer: yes ? "yes" : "no" }));
    const after = yes && l.trash ? await trashNow(l.trash, title) : { kind: "info" as const, key: "org.kept" as Key };
    setLog(addEntry({ said: "", at: Date.now(), lines: [after] }));
    onChanged();
  };

  const pick = async (l: Line, c: { id: string; title: string }) => {
    const o = withChat(l.then ?? { kind: "openChat", id: c.id, title: c.title }, c);
    const r = await run(o, realDeps(engine));
    setLog(addEntry({ said: "", at: Date.now(), lines: r.lines }));
    onChanged();
    if (r.go) onGo(r.go);
  };

  return (
    <div className="chat organizer" data-testid="organizer">
      <h1>{t(lang, "org.title")}</h1>
      <p className="mute center">{t(lang, "org.intro")}</p>
      <div className="turns">
        {log.length === 0 && <p className="mute small center">{t(lang, "org.empty")} {t(lang, "org.examples")}</p>}
        {log.map((e) => (
          <div key={e.at} className="orgturn">
            {e.said && <div className="you" dir="auto">{e.said}</div>}
            {e.lines.map((l, i) => (
              <div key={i} className={"act is-" + l.kind} data-testid="org-line">
                <span className="ck" aria-hidden="true">{l.kind === "done" ? "✓" : l.kind === "fail" ? "!" : l.kind === "ask" ? "?" : "•"}</span>
                <span className="t" dir="auto">{words(l)}</span>
                {l.go && <button className="ghost" onClick={() => onGo(l.go!)}>{t(lang, l.btn ?? "org.open")}</button>}
                {l.send && <button className="ghost" onClick={() => onToChat(l.send!)}>{t(lang, "org.toChat")}</button>}
                {l.kind === "ask" && !l.answer && (<>
                  <button className="gold" onClick={() => answer(e, i, l, true)} data-testid="org-yes">{t(lang, "org.trashYes")}</button>
                  <button className="ghost" onClick={() => answer(e, i, l, false)}>{t(lang, "org.trashNo")}</button>
                </>)}
                {l.picks && l.picks.length > 0 && (
                  <span className="picks">
                    {l.picks.map((c) => <button key={c.id} className="ghost" dir="auto" onClick={() => pick(l, c)}>{c.title || t(lang, "chat.new")}</button>)}
                  </span>
                )}
              </div>
            ))}
          </div>
        ))}
        <div ref={end} />
      </div>
      <form className="composer" onSubmit={(ev) => { ev.preventDefault(); order(draft); }}>
        <textarea rows={1} dir="auto" value={draft} onChange={(ev) => setDraft(ev.target.value)} placeholder={t(lang, "org.placeholder")} aria-label={t(lang, "org.placeholder")}
          onKeyDown={(ev) => { if (ev.key === "Enter" && !ev.shiftKey) { ev.preventDefault(); order(draft); } }} data-testid="org-box" />
        <button className="gold" disabled={!draft.trim()}>{t(lang, "org.go")}</button>
      </form>
    </div>
  );
}

/** A project's page: its chats (moved there by the Organizer), newest first. */
export function ProjectScreen({ lang, project, name, color, tick, onOpen }: {
  lang: Lang; project: string; name: string; color: string; tick: number; onOpen: (id: string) => void;
}) {
  const [rows, setRows] = useState<{ id: string; title: string; turns: number }[] | null>(null);
  useEffect(() => {
    let alive = true;
    listChats("").then((r) => { if (alive) setRows(r.filter((c) => (c.project ?? "") === project)); }).catch(() => alive && setRows([]));
    return () => { alive = false; };
  }, [project, tick]);
  return (
    <div className="projpage" data-testid="project-page">
      <header className="row">
        <span className="proj big" style={{ background: color }} aria-hidden="true">{name.slice(0, 1)}</span>
        <div><h1>{name}</h1><p className="mute">{t(lang, "proj.sub", { name })}</p></div>
      </header>
      <section className="card">
        <h3>{t(lang, "proj.chats")}</h3>
        {rows === null ? null : rows.length === 0 ? <p className="mute small">{t(lang, "proj.none", { name })}</p> : (
          <div className="projlist">
            {rows.map((r) => (
              <div key={r.id} className="act is-done">
                <span className="t" dir="auto">{r.title || t(lang, "chat.new")}</span>
                <button className="ghost" onClick={() => onOpen(r.id)}>{t(lang, "org.open")}</button>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
