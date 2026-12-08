// OCR-U1–U7 (Ali's OK 2026-12-08, combined page S5 + D2 + P3): the scanned-page reader's pieces, used by the
// Libraries screen, the chat, Settings · Add-ons and the bottom bar. One small shared store keeps them in step.
// Every button that starts something opens the SAME ask sheet first (D2) unless the reader is already there; after
// the one download "Read them" starts at once (no second ask), and nothing is ever read by itself.
import { useEffect, useState } from "react";
import { ocrDownload, ocrNow, ocrPause, ocrPauseDownload, ocrRead, ocrRemove, ocrView, onOcr, onOcrPack,
  type OcrEvent, type OcrPackView, type ReadNow, type UnreadBook } from "./ocr";
import { barLine, chatLine, doneLines, failedCheck, failText, mb, packLine, partsTotal, readButton, readingLine, timeLeft, unreadLine, unreadPages } from "./ocrText";
import { t, type Key, type Lang } from "./i18n";

// ---------- the shared store ----------

export interface OcrState {
  pack: OcrPackView | null;
  now: ReadNow | null;
  /** when this screen first saw the book being read, and at which page (for "time left": only pages it saw read) */
  started: number;
  from: number;
  /** the last finished run: { id, read, empty labels } */
  done: { id: string; read: number; empty: string[] } | null;
  /** Pause: the library and the books still to read (Resume reads them) */
  paused: { id: string; left: number[] } | null;
  errors: { id: string; title: string; why: string }[];
  /** books asked for while the reader downloads: read at once after it passed its checks */
  waiting: { id: string; books: number[] } | null;
}
let st: OcrState = { pack: null, now: null, started: 0, from: 0, done: null, paused: null, errors: [], waiting: null };
let subs: ((s: OcrState) => void)[] = [];
const set = (f: (s: OcrState) => OcrState) => { st = f(st); subs.forEach((x) => x(st)); };
let wired = false;
let emptySoFar: string[] = [];

function wire() {
  if (wired) return;
  wired = true;
  ocrView().then((pack) => set((s) => ({ ...s, pack }))).catch(() => {});
  ocrNow().then((now) => set((s) => ({ ...s, now, started: now ? Date.now() : 0, from: now?.page ?? 0 }))).catch(() => {});
  onOcrPack((pack) => set((s) => ({ ...s, pack, waiting: pack.state === "installed" ? s.waiting : null }))).catch(() => {});
  onOcr((e: OcrEvent) => set((s) => apply(s, e))).catch(() => {});
  // while the reader downloads, its line moves (every 1.5 s)
  setInterval(() => {
    if (st.pack && ["downloading", "installing"].includes(st.pack.state)) ocrView().then((pack) => set((s) => ({ ...s, pack }))).catch(() => {});
  }, 1500);
}

/** One "ocr" event into the store (exported for tests). */
export function apply(s: OcrState, e: OcrEvent, now = Date.now()): OcrState {
  if (e.finished) {
    const out = { ...s, now: null, waiting: null, done: { id: e.id, read: e.read ?? 0, empty: emptySoFar } };
    emptySoFar = [];
    return out;
  }
  if (e.paused) { emptySoFar = []; return { ...s, now: null, paused: { id: e.id, left: e.left ?? [] } }; }
  if (e.error) return { ...s, errors: [...s.errors, { id: e.id, title: e.title ?? "", why: e.error }] };
  if (e.done) { emptySoFar = [...emptySoFar, ...e.done.empty]; return s; }
  if (e.book != null) {
    const same = s.now && s.now.book === e.book && s.now.id === e.id;
    const keep = same && s.started > 0;
    return { ...s, paused: null, done: same ? s.done : null, waiting: null, started: keep ? s.started : now, from: keep ? s.from : (e.page ?? 0),
      now: { id: e.id, book: e.book, title: e.title ?? s.now?.title ?? "", page: e.page ?? 0, pages: e.pages ?? 0, left: s.now?.left ?? [] } };
  }
  return s;
}

export function useOcr(): OcrState {
  const [s, setS] = useState(st);
  useEffect(() => { wire(); subs.push(setS); setS(st); return () => { subs = subs.filter((x) => x !== setS); }; }, []);
  return s;
}
const installed = (s: OcrState) => s.pack?.state === "installed";

/** "Read them": straight to reading when the reader is there; else the ask sheet (the caller shows it). */
export function startReading(id: string, books: number[], ask: () => void) {
  if (!books.length) return;
  if (installed(st)) {
    set((s) => ({ ...s, done: null, paused: null, errors: [] }));
    ocrRead(id, books).catch((e) => set((s) => ({ ...s, errors: [...s.errors, { id, title: "", why: String(e) }] })));
  } else ask();
}

// ---------- OCR-U5: the one ask sheet (D2), and the failed-check sheet ----------

export function OcrAsk({ lang, id, books, pages, onClose }: { lang: Lang; id?: string; books?: number[]; pages: number; onClose: () => void }) {
  const s = useOcr();
  const v = s.pack;
  if (!v) return null;
  const busy = v.state === "downloading" || v.state === "installing";
  if (v.state === "installed" && s.waiting == null && !busy) {
    // the download passed: nothing more to ask (reading has started, or Settings' download ended)
    return null;
  }
  if (v.state === "failed" && failedCheck(v.error)) {
    return (
      <div className="card ask ocrask warnc" role="alertdialog" aria-labelledby="ocr-fail" data-testid="ocr-fail">
        <b id="ocr-fail">{t(lang, "ocr.failTitle")}</b>
        <p className="small">{failText(lang, v.error)}</p>
        <div className="row"><button type="button" className="gold" onClick={() => go()} data-testid="ocr-try-again">{t(lang, "ocr.tryAgain")}</button>
          <button type="button" className="ghost" onClick={onClose}>{t(lang, "ocr.close")}</button></div>
      </div>
    );
  }
  function go() {
    set((x) => ({ ...x, waiting: id && books?.length ? { id, books } : null, done: null, errors: [] }));
    ocrDownload(id, books).then(() => ocrView().then((pack) => set((x) => ({ ...x, pack })))).catch(() => {});
  }
  const total = partsTotal(v);
  return (
    <div className="card ask ocrask" role="dialog" aria-labelledby="ocr-ask" data-testid="ocr-ask">
      <b id="ocr-ask">{t(lang, "ocr.askTitle")}</b>
      <p className="mute small">{t(lang, "ocr.askSub")}</p>
      <table className="ocrparts small">
        <thead><tr><th>{t(lang, "ocr.colPart")}</th><th className="num">{t(lang, "ocr.colSize")}</th><th>{t(lang, "ocr.colLicence")}</th></tr></thead>
        <tbody>
          {v.parts.map((p) => <tr key={p.what}><td>{p.what}</td><td className="num">{mb(lang, p.size).replace(" MB", "")}</td><td>{p.licence}</td></tr>)}
          <tr className="sum"><td><b>{t(lang, "ocr.total")}</b></td><td className="num"><b data-testid="ocr-total">{mb(lang, total).replace(" MB", "")}</b></td><td className="mute">{t(lang, "ocr.totalNote")}</td></tr>
        </tbody>
      </table>
      <p className="mute small">{t(lang, "ocr.checkNote")}</p>
      <p className="small warn">{t(lang, "ocr.limit")}</p>
      {v.state === "failed" && <p className="small warn" role="alert">{failText(lang, v.error)}</p>}
      {busy ? (
        <div data-testid="ocr-downloading">
          <div className="row"><span className="grow small">{v.state === "installing" ? t(lang, "ocr.addon.installing") : t(lang, "ocr.downloading", { have: mb(lang, v.have), total: mb(lang, v.total) })}</span>
            {v.state === "downloading" && <button type="button" className="ghost" onClick={() => ocrPauseDownload().then(() => ocrView().then((pack) => set((x) => ({ ...x, pack }))))}>{t(lang, "ocr.pause")}</button>}</div>
          <div className="bar" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round((100 * v.have) / Math.max(1, v.total))}><i style={{ inlineSize: (100 * v.have) / Math.max(1, v.total) + "%" }} /></div>
        </div>
      ) : (
        <div className="row">
          <button type="button" className="gold" onClick={go} data-testid="ocr-yes">{pages > 0 ? readButton(lang, pages, false) : t(lang, "ocr.addon.download").replace("…", "")}</button>
          <button type="button" className="ghost" onClick={onClose} data-testid="ocr-no">{t(lang, "ocr.notNow")}</button>
        </div>
      )}
    </div>
  );
}

// ---------- OCR-U1: the gold line on a library ----------

export function ScannedLine({ lang, id, books }: { lang: Lang; id: string; books: UnreadBook[] }) {
  const s = useOcr();
  const [asking, setAsking] = useState(false);
  const line = unreadLine(lang, books);
  const reading = s.now?.id === id;
  if (!line || reading) return asking ? <OcrAsk lang={lang} id={id} books={books.map((b) => b.book)} pages={unreadPages(books)} onClose={() => setAsking(false)} /> : null;
  return (
    <>
      <div className="card ocrline row wrap" data-testid="ocr-line">
        <span className="grow" dir="auto">{line}</span>
        <button type="button" className="gold" onClick={() => startReading(id, books.map((b) => b.book), () => setAsking(true))} data-testid="ocr-read">{t(lang, "ocr.readThem")}</button>
      </div>
      {asking && <OcrAsk lang={lang} id={id} books={books.map((b) => b.book)} pages={unreadPages(books)} onClose={() => setAsking(false)} />}
    </>
  );
}

// ---------- OCR-U3: after books were added ----------

export function AddedScanned({ lang, id, added, onLater }: { lang: Lang; id: string; added: { book: number; title: string; empty_pages: number }[]; onLater: () => void }) {
  const [asking, setAsking] = useState(false);
  const scanned = added.filter((a) => a.empty_pages > 0);
  if (!scanned.length) return null;
  const pages = scanned.reduce((a, b) => a + b.empty_pages, 0);
  return (
    <div className="card ocrline" data-testid="ocr-added">
      {scanned.map((a) => <div key={a.book} className="small" dir="auto">{t(lang, "ocr.addedScanned", { title: "⁨" + a.title + "⁩", pages: t(lang, a.empty_pages === 1 ? "ocr.page1" : "ocr.pages", { n: a.empty_pages }) })}</div>)}
      <div className="row">
        <button type="button" className="gold" onClick={() => startReading(id, scanned.map((a) => a.book), () => setAsking(true))} data-testid="ocr-added-read">{t(lang, "ocr.readScanned")}</button>
        <button type="button" className="ghost" onClick={onLater} data-testid="ocr-added-later">{t(lang, "ocr.later")}</button>
      </div>
      {asking && <OcrAsk lang={lang} id={id} books={scanned.map((a) => a.book)} pages={pages} onClose={() => setAsking(false)} />}
    </div>
  );
}

// ---------- OCR-U7: progress on the book, Pause / Resume, then the done note ----------

const whyText = (lang: Lang, why: string) => {
  const k = ("ocr.why." + why) as Key;
  return ["book_changed", "no_ocr_pack", "slow"].includes(why) ? t(lang, k) : t(lang, "ocr.why.other", { why });
};

export function ReadingCard({ lang, id, onOpenPage }: { lang: Lang; id: string; onOpenPage?: (label: string) => void }) {
  const s = useOcr();
  const [, tick] = useState(0);
  useEffect(() => { const i = setInterval(() => tick((x) => x + 1), 1000); return () => clearInterval(i); }, []);
  const now = s.now?.id === id ? s.now : null;
  const waiting = s.waiting?.id === id && s.pack && s.pack.state !== "installed";
  const paused = s.paused?.id === id ? s.paused : null;
  const done = s.done?.id === id ? s.done : null;
  const errs = s.errors.filter((e) => e.id === id);
  if (!now && !paused && !done && !errs.length && !waiting) return null;
  // from the pages this screen saw read (a screen opened mid-way never guesses from page 0)
  const left = now ? timeLeft(lang, now.page - s.from, now.pages - s.from, Date.now() - s.started) : null;
  return (
    <div className="card prog ocrprog" data-testid="ocr-progress">
      {waiting && s.pack && <div className="small">{t(lang, "ocr.downloading", { have: mb(lang, s.pack.have), total: mb(lang, s.pack.total) })}</div>}
      {now && (
        <>
          <div className="row"><b className="grow" dir="auto">{now.title}</b>
            <button type="button" className="ghost" onClick={() => ocrPause()} data-testid="ocr-pause">{t(lang, "ocr.pause")}</button></div>
          <div className="small" data-testid="ocr-reading">{readingLine(lang, now.page, now.pages, left)}</div>
          <div className="bar" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round((100 * now.page) / Math.max(1, now.pages))}><i style={{ inlineSize: (100 * now.page) / Math.max(1, now.pages) + "%" }} /></div>
          <div className="mute small">{t(lang, "ocr.keepChatting")}</div>
        </>
      )}
      {paused && (
        <div className="row"><span className="grow small">{t(lang, "ocr.pausedLine")}</span>
          <button type="button" className="gold" onClick={() => startReading(id, paused.left, () => {})} data-testid="ocr-resume">{t(lang, "ocr.resume")}</button></div>
      )}
      {done && (() => {
        const l = doneLines(lang, done.read, done.empty);
        return (
          <div data-testid="ocr-done">
            <div className="libcheck small">{l.head}</div>
            {l.empty && <div className="mute small">{l.empty}{onOpenPage && done.empty[0] && <> · <button type="button" className="link small" onClick={() => onOpenPage(done.empty[0])}>{t(lang, "lib.openPage", { page: done.empty[0] })}</button></>}</div>}
            <button type="button" className="link small" onClick={() => set((x) => ({ ...x, done: null }))}>{t(lang, "lib.close")}</button>
          </div>
        );
      })()}
      {errs.map((e, i) => <div key={i} className="warn small" role="alert">{t(lang, "ocr.errBook", { title: e.title || "?", why: whyText(lang, e.why) })}</div>)}
    </div>
  );
}

/** OCR-U7: the line in the bottom bar while pages are read (you can keep chatting). */
export function OcrBar({ lang }: { lang: Lang }) {
  const s = useOcr();
  if (!s.now) return null;
  return <span data-testid="ocr-bar">{barLine(lang, s.now.page, s.now.pages)}</span>;
}

// ---------- OCR-U2: under a library answer ----------

export function ChatScanned({ lang, id, books }: { lang: Lang; id: string; books: UnreadBook[] }) {
  const s = useOcr();
  const [asking, setAsking] = useState(false);
  const [no, setNo] = useState(false);
  const line = chatLine(lang, books);
  if (!line || no) return null;
  if (s.now?.id === id) return <ReadingCard lang={lang} id={id} />;
  return (
    <div className="card ocrline small" data-testid="ocr-chat">
      <div dir="auto">{line} {!installed(s) && s.pack && <span className="mute">{t(lang, "ocr.chatSize", { size: mb(lang, partsTotal(s.pack)) })}</span>}</div>
      <div className="row">
        <button type="button" className="gold" onClick={() => startReading(id, books.map((b) => b.book), () => setAsking(true))} data-testid="ocr-chat-read">{t(lang, "ocr.readThem")}</button>
        <button type="button" className="ghost" onClick={() => setNo(true)} data-testid="ocr-chat-no">{t(lang, "ocr.notNow")}</button>
      </div>
      {asking && <OcrAsk lang={lang} id={id} books={books.map((b) => b.book)} pages={unreadPages(books)} onClose={() => setAsking(false)} />}
    </div>
  );
}

// ---------- OCR-U4: Settings · Add-ons ----------

export function AddonsSection({ lang }: { lang: Lang }) {
  const s = useOcr();
  const [asking, setAsking] = useState(false);
  const [removing, setRemoving] = useState(false);
  const [err, setErr] = useState("");
  const v = s.pack;
  if (!v) return null;
  const busy = v.state === "downloading" || v.state === "installing";
  return (
    <section className="card" aria-labelledby="set-addons" data-testid="set-addons">
      <h2 id="set-addons">🧩 {t(lang, "ocr.addons")}</h2>
      <p className="mute small">{t(lang, "ocr.addonsSub")}</p>
      <div className="setrow wrap" data-testid="addon-ocr">
        <span className="grow"><b>🖼 {t(lang, "ocr.addon.name")}</b><br /><span className="mute small">{t(lang, "ocr.addon.what")}</span><br />
          <span className="small" data-testid="addon-ocr-line">{packLine(lang, v)}</span></span>
        {v.state === "installed" && <span className="tag t-ok">{t(lang, "ocr.ready")}</span>}
        {v.state === "installed" && <button type="button" className="ghost" onClick={() => { setErr(""); setRemoving(true); }} data-testid="addon-ocr-remove">{t(lang, "ocr.addon.remove")}</button>}
        {!busy && v.state !== "installed" && <button type="button" className="gold" onClick={() => setAsking(true)} data-testid="addon-ocr-download">{t(lang, v.state === "paused" ? "ocr.resume" : "ocr.addon.download")}</button>}
        {v.state === "downloading" && <button type="button" className="ghost" onClick={() => ocrPauseDownload()}>{t(lang, "ocr.pause")}</button>}
        {busy && <div className="bar" aria-hidden="true"><i style={{ inlineSize: (100 * v.have) / Math.max(1, v.total) + "%" }} /></div>}
      </div>
      {asking && !busy && v.state !== "installed" && <OcrAsk lang={lang} pages={0} onClose={() => setAsking(false)} />}
      {removing && (
        <div className="confirm small" role="alertdialog" data-testid="addon-ocr-ask">
          <span><b>{t(lang, "ocr.addon.removeAsk")}</b> {t(lang, "ocr.addon.removeSub")}</span>
          <div className="row wrap">
            <button type="button" className="gold" onClick={() => ocrRemove().then((pack) => { set((x) => ({ ...x, pack })); setRemoving(false); }, (e) => { setErr(String(e) === "busy" ? t(lang, "ocr.addon.busy") : String(e)); setRemoving(false); })} data-testid="addon-ocr-yes">{t(lang, "ocr.addon.removeYes")}</button>
            <button type="button" className="ghost" onClick={() => setRemoving(false)}>{t(lang, "set.cancel")}</button>
          </div>
        </div>
      )}
      {err && <p className="small warn" role="alert">{err}</p>}
    </section>
  );
}
