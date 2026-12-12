// LIB (Ali's OK 2026-12-07): the parts the Chat and the Libraries screen share, so an answer looks the same in both
// (LIB-U7): the answer with its 📖 chips (U2), the lines under it (U4–U6), the page beside it (U3), the 📚 picker
// (U1) and the "Add 3 books to …?" card (U11).
import { useEffect, useState } from "react";
import { ChatScanned } from "./OcrParts";
import { citeFor, libraryList, libraryPage, openable, splitCites, type Citations, type CiteView, type LibView, type PageView } from "./library";
import { addAsk, chipText, checkLine, everythingLines, libCounts, markLine, metaText, notFoundLines, pageLabel } from "./libraryText";
import { t, type Lang } from "./i18n";
import { Markdown, tokenOf } from "./markdown";

/** LIB-U2: the answer's words with a 📖 chip for each citation (gold = checked, coral = not found on its page).
 *  The words are drawn like the chat's answers (Markdown: bold, headings, lists, tables); each citation is a stand-in
 *  token while the Markdown is read, then drawn as its chip in the same place. */
export function CitedAnswer({ lang, text, citations, live, onOpen }: { lang: Lang; text: string; citations?: Citations | null; live?: boolean; onOpen: (c: CiteView) => void }) {
  const pieces = splitCites(text);
  const cites = pieces.filter((p): p is Extract<typeof p, { cite: string }> => "cite" in p);
  const md = pieces.map((p) => ("text" in p ? p.text : tokenOf(p.n))).join("");
  const chip = (n: number) => {
    const p = cites.find((x) => x.n === n);
    if (!p) return null;
    const c = citeFor(citations, p);
    const cls = "citechip" + (c ? (c.ok ? " ok" : " bad") : " wait");
    const can = !!c && c.book != null && !!c.page && c.problem !== "no_page" && c.problem !== "no_book";
    return (
      <button type="button" className={cls} disabled={!can} title={p.cite} onClick={() => c && onOpen(c)} data-testid="cite-chip">
        {chipText(lang, c?.title || p.title, c?.page || p.page)}
      </button>
    );
  };
  return (
    <div className="citedanswer" data-testid="cited-answer">
      <Markdown text={md} tok={chip} caret={live ? <span className="caret" /> : null} />
    </div>
  );
}

/** LIB-U4/U5/U6: code's check, every citation still wrong (coral, with its page), what each book said. */
export function LibNotes({ lang, citations, onOpen }: { lang: Lang; citations: Citations; onOpen: (c: CiteView) => void }) {
  const line = checkLine(lang, citations);
  const bad = notFoundLines(lang, citations);
  const every = everythingLines(lang, citations);
  return (
    <div className="libnotes small" data-testid="lib-notes">
      {every?.nothing && <p className="mute" data-testid="lib-nothing">{every.nothing}</p>}
      {bad.map((b, i) => (
        <div key={i} className="warnc" data-testid="lib-not-found">
          <b>{b.head}</b> <span className="citechip bad">{chipText(lang, b.cite.title || b.cite.cite, b.cite.page || "?")}</span>
          <span> {b.why} </span>
          {b.cite.book != null && b.cite.page && b.cite.problem !== "no_page" && (
            <button type="button" className="link" onClick={() => onOpen(b.cite)} data-testid="lib-open-page">{t(lang, "lib.openPage", { page: b.cite.page })}</button>
          )}
        </div>
      ))}
      {line && <p className={line.kind === "ok" ? "libcheck" : "warn"} data-testid="lib-check">{line.text}</p>}
      <p className="mute" data-testid="lib-meta">{metaText(lang, citations)}</p>
      {citations.unread && citations.unread.length > 0 && <ChatScanned lang={lang} id={citations.library} books={citations.unread} />}
      {every && <p className="mute" data-testid="lib-each">{every.head}</p>}
    </div>
  );
}

/** LIB-U3: the real page beside the answer: its picture with the sentence marked in gold (a Word or text book:
 *  its words, the sentence marked). ‹ › go through the answer's citations. */
export function PageViewer({ lang, lib, list, at, onAt, onClose, onOpenLib }: {
  lang: Lang; lib: string; list: CiteView[]; at: number; onAt: (i: number) => void; onClose: () => void; onOpenLib?: (book: number) => void;
}) {
  const c = list[at];
  const [page, setPage] = useState<PageView | null>(null);
  const [err, setErr] = useState("");
  useEffect(() => {
    let alive = true;
    setPage(null);
    setErr("");
    if (!c || c.book == null) return;
    libraryPage(lib, c.book, c.page, c.mark).then((p) => { if (alive) setPage(p); }, (e) => { if (alive) setErr(String(e)); });
    return () => { alive = false; };
  }, [lib, c?.book, c?.page, c?.mark]);
  if (!c) return null;
  return (
    <aside className="pageview" aria-label={c.title} data-testid="page-viewer">
      <div className="row">
        <b className="grow" dir="auto">{c.title}</b>
        <span className="mute small" data-testid="page-label">{pageLabel(lang, { page: c.page, pages: page?.pages ?? 0 })}</span>
        <button type="button" className="ghost mini" onClick={onClose} aria-label={t(lang, "lib.close")} data-testid="page-close">✕</button>
      </div>
      {!page && !err && <p className="mute small">{t(lang, "lib.pageLoading")}</p>}
      {err && <p className="warn small" data-testid="page-failed">{err === "book_changed" ? t(lang, "lib.pageChanged") : t(lang, "lib.pageFailed", { why: err })}</p>}
      {page && page.picture && (
        <div className="pagepic" data-testid="page-picture">
          <img src={page.picture} alt={pageLabel(lang, page)} width={page.width} height={page.height} />
          {page.marks.map(([x0, y0, x1, y1], i) => (
            <i key={i} className="goldmark" data-testid="page-mark"
              style={{ left: (x0 / page.width) * 100 + "%", top: (y0 / page.height) * 100 + "%", width: ((x1 - x0) / page.width) * 100 + "%", height: ((y1 - y0) / page.height) * 100 + "%" }} />
          ))}
        </div>
      )}
      {page && !page.picture && (
        <div className="pagetext" dir="auto" data-testid="page-text">
          {page.span.length === 2 ? (<>
            {page.text.slice(0, page.span[0])}<mark data-testid="page-mark">{page.text.slice(page.span[0], page.span[1])}</mark>{page.text.slice(page.span[1])}
          </>) : page.text}
        </div>
      )}
      {page && <p className="mute small" data-testid="page-markline">{markLine(lang, page)}</p>}
      <div className="row wrap">
        <button type="button" className="ghost" disabled={at <= 0} title={t(lang, "lib.prevTitle")} onClick={() => onAt(at - 1)} data-testid="page-prev">{t(lang, "lib.prev")}</button>
        <button type="button" className="ghost" disabled={at >= list.length - 1} title={t(lang, "lib.nextTitle")} onClick={() => onAt(at + 1)} data-testid="page-next">{t(lang, "lib.next")}</button>
        {onOpenLib && <button type="button" className="ghost" onClick={() => onOpenLib(c.book!)} data-testid="page-open-lib">{t(lang, "lib.openIn")}</button>}
      </div>
    </aside>
  );
}

/** LIB-U3: which citation to show when a 📖 is tapped (its place among the answer's pages). */
export function viewerAt(citations: Citations | null | undefined, c: CiteView): { list: CiteView[]; at: number } {
  const list = openable(citations);
  const at = list.findIndex((x) => x.book === c.book && x.page === c.page && x.mark === c.mark);
  if (at >= 0) return { list, at };
  return { list: [...list, c], at: list.length };
}

/** LIB-U1: 📚 in the chat box, or "Change" on "📚 Using …": the library for this chat, or let the AI pick. */
export function LibraryPicker({ lang, current, onPick, onClose }: { lang: Lang; current: string | null; onPick: (id: string | null) => void; onClose: () => void }) {
  const [libs, setLibs] = useState<LibView[] | null>(null);
  useEffect(() => { libraryList().then(setLibs, () => setLibs([])); }, []);
  return (
    <div className="clipmenu libpick" role="menu" data-testid="lib-picker">
      <b className="small">{t(lang, "lib.pickTitle")}</b>
      <button type="button" role="menuitemradio" aria-checked={current === null} className={current === null ? "on" : ""} onClick={() => { onPick(null); onClose(); }} data-testid="lib-pick-auto">✦ {t(lang, "lib.pickAuto")}</button>
      {libs?.map((l) => (
        <button key={l.id} type="button" role="menuitemradio" aria-checked={current === l.id} className={current === l.id ? "on" : ""} onClick={() => { onPick(l.id); onClose(); }} data-testid="lib-pick">
          📚 <span dir="auto">{l.name}</span> <span className="mute small">{libCounts(lang, l)}</span>
        </button>
      ))}
      {libs && libs.length === 0 && <p className="mute small">{t(lang, "lib.pickNone")}</p>}
    </div>
  );
}

/** LIB-U11: "Add 3 books to 📚 Crane manuals?" — Add / Another library… / Cancel. Nothing happens before Add. */
export function AddAskCard({ lang, lib, books, pages, onAdd, onOther, onCancel, busy }: {
  lang: Lang; lib: string; books: number; pages: number; onAdd: () => void; onOther: () => void; onCancel: () => void; busy?: boolean;
}) {
  if (books === 0) return (
    <div className="card ask libq" data-testid="lib-add-ask">
      <b>{t(lang, "lib.addNoBooks")}</b>
      <div className="row"><button type="button" className="ghost" onClick={onCancel} data-testid="lib-add-cancel">{t(lang, "lib.cancel")}</button></div>
    </div>
  );
  const a = addAsk(lang, lib, books, pages);
  return (
    <div className="card ask libq" data-testid="lib-add-ask">
      <b>{a.title}</b>
      <div className="mute small">{a.sub}</div>
      <div className="row wrap">
        <button type="button" className="gold" disabled={busy} onClick={onAdd} data-testid="lib-add-yes">{t(lang, "lib.addYes")}</button>
        <button type="button" className="ghost" disabled={busy} onClick={onOther} data-testid="lib-add-other">{t(lang, "lib.addOther")}</button>
        <button type="button" className="ghost" disabled={busy} onClick={onCancel} data-testid="lib-add-cancel">{t(lang, "lib.cancel")}</button>
      </div>
    </div>
  );
}
