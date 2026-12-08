// 📚 Libraries (Ali's OK 2026-12-07, LIB-U7–U10, U12; the L2 + B4 mock-up): libraries on the left, each kept apart;
// an ask box on top whose answers look like the chat's; add books / a folder / drop files; "Watch its folder"
// (off until switched on); Remove… asks first and never touches the file. Everything stays on this laptop.
import { useEffect, useRef, useState } from "react";
import { onChat } from "./chat";
import { apply, busy, newTurn, type Turn } from "./chatText";
import { onAttach } from "./attach";
import { CitedAnswer, LibNotes, PageViewer, viewerAt } from "./LibAnswer";
import { libraryAddChips, libraryBooks, libraryList, libraryNew, libraryPick, libraryRemove, libraryScan, libraryWatch, onLibrary,
  type AddOut, type AddStep, type BookRow, type CiteView, type Gone, type LibView } from "./library";
import { addedDate, booksText, libCounts, nameError, pagesText, progressLines } from "./libraryText";
import { AddedScanned, ReadingCard, ScannedLine, useOcr } from "./OcrParts";
import { t, type Lang } from "./i18n";

const initials = (s: string) => Array.from(s.replace(/[^\p{L}\p{N} ]/gu, "").trim().split(/\s+/).slice(0, 2).map((w) => Array.from(w)[0] ?? "").join("")).join("").toUpperCase() || "📖";

export function LibrariesScreen({ lang, open, chatBusy, onAsk }: {
  lang: Lang;
  /** "Open in 📚 Libraries" from a page: this library (and book) selected. n changes each time. */
  open?: { lib: string; book?: number; n: number } | null;
  chatBusy: boolean;
  /** The ask box: a new chat that reads this library (its answer shows here, and is saved as a chat). */
  onAsk: (text: string, lib: string) => void;
}) {
  const [libs, setLibs] = useState<LibView[] | null>(null);
  const [sel, setSel] = useState<string | null>(null);
  const [books, setBooks] = useState<BookRow[]>([]);
  const [making, setMaking] = useState(false);
  const [name, setName] = useState("");
  const [nameErr, setNameErr] = useState("");
  const [q, setQ] = useState("");
  const [asked, setAsked] = useState<Turn | null>(null);
  const [viewer, setViewer] = useState<{ list: CiteView[]; at: number } | null>(null);
  const [adding, setAdding] = useState<{ steps: AddStep[]; out: AddOut | null } | null>(null);
  const [removing, setRemoving] = useState<BookRow | null>(null);
  const [gone, setGone] = useState<Gone[]>([]);
  const [note, setNote] = useState("");
  const [hl, setHl] = useState<number | null>(null);
  const lib = libs?.find((l) => l.id === sel) ?? null;
  // OCR-U1/U7: the books with scanned pages not read yet; the list is fetched again after each book is read
  const ocr = useOcr();
  const unread = books.filter((b) => (b.unread ?? 0) > 0).map((b) => ({ book: b.book, title: b.title, pages: b.unread ?? 0 }));
  const doneKey = ocr.done ? ocr.done.id + ":" + ocr.done.read : "";
  useEffect(() => { if (sel && doneKey) { libraryBooks(sel).then(setBooks).catch(() => {}); refresh(sel); } }, [doneKey]); // eslint-disable-line react-hooks/exhaustive-deps
  const selRef = useRef(sel);
  selRef.current = sel;
  const askingRef = useRef(false);

  const refresh = (keep?: string) => libraryList().then((l) => {
    setLibs(l);
    setSel((s) => keep ?? (s && l.some((x) => x.id === s) ? s : l.find((x) => x.books > 0)?.id ?? l[0]?.id ?? null));
  }).catch(() => setLibs([]));
  useEffect(() => { refresh(); }, []);
  useEffect(() => { if (sel) libraryBooks(sel).then(setBooks).catch(() => setBooks([])); else setBooks([]); setGone([]); setRemoving(null); }, [sel]);
  // "Open in 📚 Libraries": that library, that book shown
  const openSeen = useRef(0);
  useEffect(() => {
    if (!open || open.n === openSeen.current) return;
    openSeen.current = open.n;
    setSel(open.lib);
    setHl(open.book ?? null);
  });

  // the reading card (LIB-U8) and the watched folder's news (LIB-U9)
  useEffect(() => {
    let off: (() => void) | undefined;
    let alive = true;
    onLibrary((e) => {
      if (e.id !== selRef.current) return;
      if (e.step) setAdding((a) => ({ steps: [...(a?.out ? [] : a?.steps ?? []), e.step!], out: null }));
      if (e.watched) {
        if (e.watched.added.length) setNote(t(lang, "lib.watchedAdded", { list: e.watched.added.map((a) => a.title).join(", ") }));
        setGone(e.watched.gone);
        refresh(selRef.current ?? undefined);
        libraryBooks(selRef.current!).then(setBooks).catch(() => {});
      }
    }).then((f) => { if (alive) off = f; else f(); });
    return () => { alive = false; off?.(); };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  // the ask box's answer: the same chat events, drawn here the way the chat draws them
  useEffect(() => {
    let off: (() => void) | undefined;
    let alive = true;
    onChat((e) => { if (askingRef.current) setAsked((tn) => (tn ? apply(tn, e) : tn)); if (e.kind === "done" || e.kind === "error") askingRef.current = false; })
      .then((f) => { if (alive) off = f; else f(); });
    return () => { alive = false; off?.(); };
  }, []);
  // LIB-U8: files dropped on the window while this screen is open go into the selected library
  useEffect(() => {
    let off: (() => void) | undefined;
    let alive = true;
    onAttach((o) => { if (selRef.current && o.pending.length) add(() => libraryAddChips(selRef.current!)); }).then((f) => { if (alive) off = f; else f(); });
    return () => { alive = false; off?.(); };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const add = (run: () => Promise<AddOut>) => {
    const id = selRef.current;
    if (!id) return;
    setNote("");
    setAdding({ steps: [], out: null });
    run().then((out) => {
      if (out.cancelled) { setAdding(null); return; }
      setAdding({ steps: [], out });
      refresh(id);
      libraryBooks(id).then(setBooks).catch(() => {});
    }, (e) => { setAdding(null); setNote(t(lang, "lib.err.other", { why: String(e) })); });
  };
  const create = () => {
    libraryNew(name).then((l) => { setMaking(false); setName(""); setNameErr(""); refresh(l.id); }, (e) => setNameErr(nameError(lang, String(e))));
  };
  const ask = () => {
    if (!q.trim() || !lib || chatBusy) return;
    askingRef.current = true;
    setAsked(newTurn(q));
    setViewer(null);
    onAsk(q, lib.id);
    setQ("");
  };
  const watch = (on: boolean) => {
    if (!lib) return;
    libraryWatch(lib.id, on).then(() => { refresh(lib.id); if (on) libraryScan(lib.id).then((r) => { setGone(r.gone); if (r.added.length) { setNote(t(lang, "lib.watchedAdded", { list: r.added.map((a) => a.title).join(", ") })); libraryBooks(lib.id).then(setBooks); refresh(lib.id); } }).catch(() => {}); })
      .catch((e) => setNote(t(lang, "lib.err.other", { why: String(e) })));
  };
  const remove = (b: BookRow) => {
    if (!lib) return;
    libraryRemove(lib.id, b.book).then(() => { setRemoving(null); setGone((g) => g.filter((x) => x.book !== b.book)); libraryBooks(lib.id).then(setBooks); refresh(lib.id); })
      .catch((e) => setNote(t(lang, "lib.err.other", { why: String(e) })));
  };
  const prog = adding && lib ? progressLines(lang, lib.name, adding.steps, adding.out) : null;

  return (
    <div className="libscreen" data-testid="libraries">
      <header>
        <h1>{t(lang, "lib.title")}</h1>
        <p className="mute">{t(lang, "lib.sub")}</p>
      </header>
      <div className="libcols">
        <nav className="liblist" aria-label={t(lang, "lib.title")}>
          {libs?.map((l) => (
            <button key={l.id} type="button" className={"libi" + (l.id === sel ? " on" : "")} aria-current={l.id === sel} onClick={() => setSel(l.id)} data-testid="lib-item">
              <span dir="auto" className="grow">{l.name}</span> <span className="mute small">{l.books}</span>
            </button>
          ))}
          {libs && libs.length === 0 && !making && <p className="mute small">{t(lang, "lib.none")}</p>}
          {making ? (
            <form className="libnew" onSubmit={(e) => { e.preventDefault(); create(); }}>
              <input autoFocus dir="auto" value={name} onChange={(e) => { setName(e.target.value); setNameErr(""); }} placeholder={t(lang, "lib.newName")} aria-label={t(lang, "lib.newName")} data-testid="lib-new-name" />
              {nameErr && <p className="warn small" data-testid="lib-new-error">{nameErr}</p>}
              <div className="row"><button type="submit" className="gold" data-testid="lib-new-create">{t(lang, "lib.create")}</button><button type="button" className="ghost" onClick={() => { setMaking(false); setNameErr(""); }}>{t(lang, "lib.cancel")}</button></div>
            </form>
          ) : <button type="button" className="ghost" onClick={() => setMaking(true)} data-testid="lib-new">{t(lang, "lib.new")}</button>}
        </nav>
        {lib && (
          <section className="libmain">
            <form className="composer libask" onSubmit={(e) => { e.preventDefault(); ask(); }}>
              <input dir="auto" value={q} onChange={(e) => setQ(e.target.value)} placeholder={t(lang, "lib.ask", { name: lib.name })} aria-label={t(lang, "lib.ask", { name: lib.name })} data-testid="lib-ask" />
              <button type="submit" className="gold" disabled={!q.trim() || chatBusy || lib.books === 0} data-testid="lib-ask-btn">{t(lang, "lib.askBtn")}</button>
            </form>
            {asked && (
              <div className={viewer ? "chatsplit" : "chatone"}>
                <div className="turns">
                  <div className="turn">
                    <div className="you" dir="auto">{asked.user}</div>
                    <div className="ans">
                      {busy(asked) && !asked.answer && <p className="mute small">{t(lang, "chat.thinking")}</p>}
                      {asked.answer && <CitedAnswer lang={lang} text={asked.answer} citations={asked.citations} live={busy(asked)} onOpen={(c) => setViewer(viewerAt(asked.citations, c))} />}
                      {asked.citations && asked.done && <LibNotes lang={lang} citations={asked.citations} onOpen={(c) => setViewer(viewerAt(asked.citations, c))} />}
                      {asked.done && <p className="mute small">{t(lang, "lib.askNote")}</p>}
                    </div>
                  </div>
                </div>
                {viewer && asked.citations && <PageViewer lang={lang} lib={asked.citations.library} list={viewer.list} at={viewer.at} onAt={(at) => setViewer((v) => (v ? { ...v, at } : v))} onClose={() => setViewer(null)} />}
              </div>
            )}
            <div className="row wrap">
              <h2 className="grow" dir="auto">📚 {lib.name} <span className="mute small">{libCounts(lang, lib)}</span></h2>
            </div>
            <div className="row wrap">
              <button type="button" className="gold" disabled={!!adding && !adding.out} onClick={() => add(() => libraryPick(lib.id, false))} data-testid="lib-add-books">{t(lang, "lib.addBooks")}</button>
              <button type="button" className="ghost" disabled={!!adding && !adding.out} onClick={() => add(() => libraryPick(lib.id, true))} data-testid="lib-add-folder">{t(lang, "lib.addFolder")}</button>
              <label className="toggle small" data-testid="lib-watch">
                <input type="checkbox" checked={lib.watch} onChange={(e) => watch(e.target.checked)} /> <span>{t(lang, "lib.watch")}</span>
              </label>
              <span className="mute small">{t(lang, "lib.drop")}</span>
            </div>
            {lib.watch && (
              <div className="card small" data-testid="lib-watching">
                <div dir="auto">{t(lang, "lib.watching", { folder: lib.folder })}</div>
                <div className="mute">{t(lang, "lib.watchHelp")}</div>
              </div>
            )}
            {note && <p className="small libcheck" dir="auto" data-testid="lib-note">{note}</p>}
            <ScannedLine lang={lang} id={lib.id} books={unread} />
            <ReadingCard lang={lang} id={lib.id} />
            {prog && (
              <div className="card prog" data-testid="lib-progress">
                <div className="row"><b className="grow">{prog.head}</b><span className="mute small">{prog.count}</span></div>
                <div className="bar" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(prog.share * 100)}><i style={{ inlineSize: prog.share * 100 + "%" }} /></div>
                {prog.lines.map((l, i) => <div key={i} className="mute small" dir="auto">{l}</div>)}
                <div className="mute small">{t(lang, "lib.notChanged")}</div>
                {adding?.out && <button type="button" className="link small" onClick={() => setAdding(null)}>{t(lang, "lib.close")}</button>}
              </div>
            )}
            {adding?.out && <AddedScanned lang={lang} id={lib.id} added={adding.out.added} onLater={() => setAdding(null)} />}
            {gone.map((g) => (
              <div key={g.book} className="card ask libq" data-testid="lib-gone">
                <b dir="auto">{t(lang, "lib.goneAsk", { title: g.title, lib: lib.name })}</b>
                <div className="mute small">{t(lang, "lib.removeSub")}</div>
                <div className="row"><button type="button" className="gold" onClick={() => { const b = books.find((x) => x.book === g.book); if (b) remove(b); else setGone((x) => x.filter((y) => y.book !== g.book)); }} data-testid="lib-gone-remove">{t(lang, "lib.removeYes")}</button>
                  <button type="button" className="ghost" onClick={() => setGone((x) => x.filter((y) => y.book !== g.book))} data-testid="lib-gone-keep">{t(lang, "lib.goneKeep")}</button></div>
              </div>
            ))}
            {books.length === 0 && !adding && <p className="mute">{t(lang, "lib.noBooks")}</p>}
            <ul className="books">
              {books.map((b, i) => (
                <li key={b.book} className={"book" + (hl === b.book ? " hl" : "")} ref={hl === b.book ? (el) => el?.scrollIntoView?.({ block: "nearest" }) : undefined} data-testid="lib-book">
                  <span className={"cover" + (i % 2 ? " g" : "")} aria-hidden="true">{initials(b.title)}</span>
                  <div className="grow">
                    <div className="name" dir="auto">{b.title}</div>
                    <div className="mute small">{t(lang, "lib.bookLine", { pages: pagesText(lang, b.pages), date: addedDate(lang, b.added) })}
                      {(b.unread ?? 0) > 0 && " · " + t(lang, "ocr.bookScanned", { n: b.unread ?? 0 })}
                      {!b.file_ok && <span className="warn"> · {t(lang, "lib.bookMissing")}</span>}</div>
                    {(b.unread ?? 0) > 0 && <span className={"tag " + (ocr.now?.book === b.book ? "t-dl" : "t-warn")} data-testid="lib-not-searchable">{ocr.now?.book === b.book ? t(lang, "ocr.reading", { page: ocr.now.page, pages: ocr.now.pages }) : t(lang, "ocr.notSearchable")}</span>}
                  </div>
                  <button type="button" className="ghost" onClick={() => setRemoving(b)} data-testid="lib-remove">{t(lang, "lib.remove")}</button>
                </li>
              ))}
            </ul>
            {removing && (
              <div className="card ask libq" data-testid="lib-remove-ask">
                <b dir="auto">{t(lang, "lib.removeAsk", { title: removing.title, lib: lib.name })}</b>
                <div className="mute small">{t(lang, "lib.removeSub")}</div>
                <div className="row"><button type="button" className="gold" onClick={() => remove(removing)} data-testid="lib-remove-yes">{t(lang, "lib.removeYes")}</button>
                  <button type="button" className="ghost" onClick={() => setRemoving(null)} data-testid="lib-remove-cancel">{t(lang, "lib.cancel")}</button></div>
              </div>
            )}
            <p className="mute small">🔒 {t(lang, "lib.private")} · {booksText(lang, lib.books)}</p>
          </section>
        )}
      </div>
    </div>
  );
}
