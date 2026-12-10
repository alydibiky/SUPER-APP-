// 📄 PDF (Ali's picks R5 W5 N5 E4 C3 C4; the combined page he OK'd 2026-12-07, U1–U12). Like Edge's PDF reader:
// tabs on top, one toolbar in Edge's order (Contents, Search, zoom, Rotate, Page view, Read aloud, Highlight, Draw,
// Erase, Add text) and our extras in the same bar (Fill, Sign, Note | ✦ Ask, Organise, Convert | Save). Ctrl+F,
// Ctrl+S, Ctrl+P and Ctrl+scroll work like Edge. Notes sit beside their sentence in a margin that makes room (N5);
// on a phone each note sits under its sentence. Everything Ali adds is kept by the PDF's fingerprint and comes back
// next time; Save always makes a NEW copy. Nothing leaves this laptop.
import { useEffect, useMemo, useRef, useState } from "react";
import "./pdf.css";
import { t, type Key, type Lang } from "./i18n";
import {
  box, highlightRects, lane, layoutToRead, makeAnchor, mergeLayout, markAt, markBox, movePage, newId, parseParts, turnsByPage, pdfCall, pdfNotesToLibrary, pdfOpenMade, pdfPick, pdfReadInk, restoredParts, sentenceAt, zoomStep,
  type Answer, type FileView, type PageLayout, type Hit, type Mark, type Note, type Opened, type Rendered,
  coverSize, textRect, takePdfOpen } from "./pdf";
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";
import { PdfOfficeOffer } from "./PdfOffice";
import { addStroke, DRAW_COLORS, dropInk, inkSvg, sentenceNear } from "./ink";
import { ask, inkAt, inkOutcome, recolour, inkView, modelCameOn, modelOn, nextToRead, photosKey, setLive, tagPlace, type LiveMap } from "./inkState";
import { InkMenu, InkTag } from "./InkTag";
import { getView } from "./models";
import { libraryList, type LibView } from "./library";
import { HAND_FONTS, alphaBox, drop, fitIn, inkOnly, inside, isPicture, keep, moveRect, onCorner, readSigns, sizeRect, used, verdict, SIGNS_KEY, type KeptSign, type SignedState } from "./sign";

/** Notes with words in them (an empty card adds nothing to a library). */
const written = (notes: Note[]) => notes.filter((n) => n.text.trim()).length;

type Tool = "" | "highlight" | "draw" | "erase" | "text" | "cover" | "sign" | "stamp" | "note";
type Panel = "" | "contents" | "search" | "sign" | "organise" | "convert";
interface Tab {
  file: FileView; doc: Opened | null; error: string; zoom: number; turn: number; two: boolean;
  notes: Note[]; marks: Mark[]; fills: Record<string, string>; restored: [string, number][] | null; saved: string;
  /** fit the page to the view's width once it is shown (a phone opens pages like Edge: the whole width) */
  fit: boolean;
  /** SD3: the signing record as the last page when saving (off by default) */
  recordPage?: boolean;
  /** SD2: the signature line was looked for in this tab (once) */
  spotted?: boolean;
}
interface Done { text: string; id?: string; bad?: boolean; notes?: boolean }

const COLORS: Record<string, readonly string[]> = { highlight: ["#facc15", "#4ade80", "#f472b6", "#60a5fa"], draw: DRAW_COLORS };
const PT = 4 / 3; // Edge's 100 %: one point is 4/3 of a screen pixel

export function PdfScreen({ lang, onAsk, onOpenModels }: { lang: Lang; onAsk?: () => void; onOpenModels?: () => void }) {
  // the open tabs live on while Ali is in the chat or another screen (like Edge keeps its tabs)
  const [tabs, setTabs] = useState<Tab[]>(() => openTabs.tabs);
  const [on, setOn] = useState(() => openTabs.on);
  useEffect(() => { openTabs.tabs = tabs; openTabs.on = on; }, [tabs, on]);
  const [tool, setTool] = useState<Tool>("");
  const [panel, setPanel] = useState<Panel>("");
  const [color, setColor] = useState<Record<string, string>>({ highlight: COLORS.highlight[0], draw: COLORS.draw[0] });
  const [done, setDone] = useState<Done | null>(null);
  const [libAsk, setLibAsk] = useState<{ libs: LibView[]; pick: string } | null>(null);
  const [busy, setBusy] = useState("");
  const [page, setPage] = useState(0);
  const [hits, setHits] = useState<Record<string, Hit[]>>({});
  const [narrow, setNarrow] = useState(() => typeof window !== "undefined" && window.innerWidth < 760);
  const [spot, setSpot] = useState<{ id: string; page: number; rect: number[]; label: string } | "finding" | null>(null);
  const [checking, setChecking] = useState(false);
  const tab = tabs[on] as Tab | undefined;
  const tr = (k: string, v?: Record<string, string | number>) => t(lang, k as Key, v);

  useEffect(() => {
    const f = () => setNarrow(window.innerWidth < 760);
    window.addEventListener("resize", f);
    return () => window.removeEventListener("resize", f);
  }, []);

  const patch = (i: number, p: Partial<Tab>) => setTabs((ts) => ts.map((x, k) => (k === i ? { ...x, ...p } : x)));

  async function open(files: FileView[]) {
    let next = tabs.length;
    for (const f of files) {
      const have = tabs.findIndex((x) => x.file.id === f.id);
      if (have >= 0) { setOn(have); continue; }
      const fresh: Tab = { file: f, doc: null, error: "", zoom: 100, turn: 0, two: false, notes: [], marks: [], fills: {}, restored: null, saved: "", fit: false };
      setTabs((ts) => [...ts, fresh]);
      setOn(next++);
      const r = await pdfCall<Opened & Answer>("open", [f.id]).catch((e) => ({ ok: false, refused: String(e) }) as Opened & Answer);
      setTabs((ts) => ts.map((x) => (x.file.id !== f.id ? x : r.ok
        ? { ...x, doc: r, fit: true, notes: r.notes, marks: r.marks, fills: Object.fromEntries(r.fields.map((fl) => [fl.name, fl.value])),
            restored: r.notes.length + r.marks.length ? restoredParts(r.notes, r.marks) : null, saved: r.saved }
        : { ...x, error: r.refused ?? "failed" })));
    }
    setPage(0);
  }
  const pick = async () => open(await pdfPick(false));
  // SH2: a PDF sent from the phone with "Open in PDF" opens here
  useEffect(() => { const w = takePdfOpen(); if (w.length) void open(w); }, []); // eslint-disable-line react-hooks/exhaustive-deps
  const close = (i: number) => { setTabs((ts) => ts.filter((_, k) => k !== i)); setOn((o) => Math.max(0, o > i ? o - 1 : Math.min(o, tabs.length - 2))); };

  // keep every change by the PDF's fingerprint (a short wait so a stroke is one save)
  const keepTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const keepNow = useRef<(() => Promise<unknown>) | null>(null); // the change still waiting to be kept
  function changed(notes: Note[], marks: Mark[]) {
    if (!tab?.doc) return;
    patch(on, { notes, marks }); // the "Restored" line stays until its ✕: hiding it here moved the page under the pen
    const id = tab.file.id, sha = tab.doc.sha;
    if (keepTimer.current) clearTimeout(keepTimer.current);
    const run = () => { keepNow.current = null; keepTimer.current = null; return pdfCall("keep", [id], { sha, data: { notes, marks } }).catch(() => setDone({ text: tr("pdf.err.keep"), bad: true })); };
    keepNow.current = run;
    keepTimer.current = setTimeout(run, 500);
  }
  /** Save reads what is kept: a change made in the last half second is kept first (found 2026-12-09: Save right
   *  after placing a signature saved the copy without it). */
  async function flushKeep() {
    if (keepTimer.current) clearTimeout(keepTimer.current);
    const run = keepNow.current;
    if (run) await run();
  }

  async function save() {
    if (!tab?.doc || busy) return;
    const fills = Object.fromEntries(Object.entries(tab.fills).filter(([k, v]) => v !== (tab.doc!.fields.find((f) => f.name === k)?.value ?? "")));
    setBusy("save");
    await flushKeep();
    const args: Record<string, unknown> = Object.keys(fills).length ? { fills } : {};
    if (tab.recordPage && tab.marks.some((m) => m.kind === "sign")) args.record_page = true;
    const r = await pdfCall<Answer>("save", [tab.file.id], args).catch((e): Answer => ({ ok: false, refused: String(e) }));
    setBusy("");
    const nm = String(r.name ?? baseName(String(r.path)));
    setDone(r.ok ? { text: tr(r.signed ? "sg.saved" : "pdf.saved", { name: nm }), id: r.id as string, notes: written(tab.notes) > 0 } : { text: errText(r), bad: true });
  }
  // Save → "Also add my notes to a library…": asked first (it writes into Ali's library), then added
  async function offerLibrary() {
    const libs = await libraryList().catch(() => [] as LibView[]);
    setLibAsk({ libs, pick: libs[0]?.id ?? "" });
  }
  async function addToLibrary() {
    if (!tab || !libAsk?.pick || busy) return;
    const lib = libAsk.libs.find((l) => l.id === libAsk.pick)!;
    setBusy("library");
    try {
      await flushKeep();
      const r = await pdfNotesToLibrary(tab.file.id, lib.id, written(tab.notes), tab.file.name);
      setDone({ text: tr(r.replaced ? "pdf.lib.replaced" : "pdf.lib.added", { n: r.notes, lib: lib.name, title: r.title }) });
      setLibAsk(null);
    } catch (e) {
      setDone({ text: errText({ ok: false, refused: String(e) }), bad: true });
    } finally { setBusy(""); }
  }
  const errText = (r: Answer) => {
    const k = `pdf.err.${r.refused}`;
    const known = tr(k);
    return known !== k ? known : tr("pdf.err.other", { why: String(r.refused ?? "") + (r.detail ? `: ${r.detail}` : "") });
  };

  // Edge's keys
  useEffect(() => {
    const f = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey) || !tab) return;
      const k = e.key.toLowerCase();
      if (k === "f") { e.preventDefault(); setPanel("search"); setTimeout(() => document.getElementById("pdfq")?.focus(), 0); }
      else if (k === "s") { e.preventDefault(); save(); }
      else if (k === "p") { e.preventDefault(); window.print(); }
      else if (k === "=" || k === "+") { e.preventDefault(); patch(on, { zoom: zoomStep(tab.zoom, 1) }); }
      else if (k === "-") { e.preventDefault(); patch(on, { zoom: zoomStep(tab.zoom, -1) }); }
    };
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  });

  // Read aloud: this page's text, by the laptop's own voices
  const [reading, setReading] = useState(false);
  function readAloud() {
    const s = window.speechSynthesis;
    if (!s || !tab?.doc) return;
    if (reading) { s.cancel(); setReading(false); return; }
    const L = tab.doc.layout[page];
    if (!L) { pageLayouts(tab.file.id, [page]).then((got) => { if (got[page]) readAloud(); }); return; } // read the page first
    const u = new SpeechSynthesisUtterance(L.text);
    u.lang = L?.rtl ? "ar-EG" : "en-GB";
    u.onend = () => setReading(false);
    s.speak(u);
    setReading(true);
  }

  // Task 12: more pages' sentences (a large PDF opens with only its first pages read)
  async function pageLayouts(id: string, ps: number[]): Promise<Record<number, PageLayout>> {
    const r = await pdfCall<Answer & { pages?: Record<string, PageLayout> }>("layout_pages", [id], { pages: ps }).catch((): Answer => ({ ok: false }));
    const got: Record<number, PageLayout> = {};
    if (r.ok && r.pages) for (const [k, v] of Object.entries(r.pages)) got[Number(k)] = v;
    setTabs((ts) => ts.map((x) => (x.file.id === id && x.doc ? { ...x, doc: { ...x.doc, layout: mergeLayout(x.doc.layout, got) } } : x)));
    return got;
  }

  // SD2: when Sign is turned on, the signature line is looked for once per PDF; Ali is asked before anything is put
  async function findSpot() {
    if (!tab?.doc || tab.spotted) return;
    const id = tab.file.id;
    patch(on, { spotted: true });
    setSpot("finding");
    const r = await pdfCall<Answer & { spot?: { page: number; rect: number[]; label: string } | null }>("sign_spot", [id]).catch((): Answer => ({ ok: false }));
    const got = r.ok ? (r.spot as { page: number; rect: number[]; label: string } | null) : null;
    setSpot(got ? { id, ...got } : null);
    if (got) { setPage(got.page); document.getElementById(`pdfp-${got.page}`)?.scrollIntoView({ block: "center" }); }
    else if (r.ok) setDone({ text: tr("sg.not_found") });
  }
  async function putThere() {
    if (!tab?.doc || !spot || spot === "finding") return;
    const list = readSigns((k) => { try { return localStorage.getItem(k); } catch { return null; } });
    const s0 = list[0];
    if (!s0) { setDone({ text: tr("sg.need_one"), bad: true }); return; }
    const im = new Image();
    im.src = s0.img;
    await im.decode().catch(() => {});
    const m: Mark = { id: newId("s"), kind: "sign", page: spot.page, color: "#1d4ed8", img: s0.img, rect: fitIn(spot.rect, im.naturalWidth || 3, im.naturalHeight || 1) };
    try { localStorage.setItem(SIGNS_KEY, JSON.stringify(used(list, s0.id, Date.now()))); } catch { /* private mode */ }
    changed(tab.notes, [...tab.marks, m]);
    setSpot(null);
    setTool("");
  }
  const openSigned = (id: string, name: string) => open([{ id, name, size: 0 }]);

  async function ask() {
    if (!tab) return;
    try { await flushKeep(); if (inTauri()) await invoke("pdf_to_chat", { id: tab.file.id }); onAsk?.(); }
    catch (e) { setDone({ text: tr("pdf.err.other", { why: String(e) }), bad: true }); }
  }

  const toolBtn = (k: Tool, icon: string, label: string, testid?: string) => (
    <button className={"pdfbtn" + (tool === k ? " on" : "")} aria-pressed={tool === k} disabled={!tab?.doc}
      onClick={() => { setTool(tool === k ? "" : k); if (k === "sign" || k === "stamp") setPanel(tool === k ? "" : "sign"); if (k === "sign" && tool !== k) void findSpot(); }} data-testid={testid ?? `pdf-tool-${k}`} title={label}>
      <span aria-hidden="true">{icon}</span><span className="lbl">{label}</span>
    </button>
  );
  const panelBtn = (k: Panel, icon: string, label: string) => (
    <button className={"pdfbtn" + (panel === k ? " on" : "")} aria-pressed={panel === k} disabled={!tab?.doc}
      onClick={() => setPanel(panel === k ? "" : k)} data-testid={`pdf-btn-${k}`} title={label}><span aria-hidden="true">{icon}</span><span className="lbl">{label}</span></button>
  );

  return (
    <section className="pdf" data-testid="pdf">
      <div className="pdftabs" role="tablist">
        {tabs.map((x, i) => (
          <div key={x.file.id} className={"pdftab" + (i === on ? " on" : "")} role="tab" aria-selected={i === on} data-testid="pdf-tab">
            <button className="pdftabname" onClick={() => { setOn(i); setPage(0); }}>📄 {x.file.name}</button>
            <button className="pdftabx" aria-label={tr("pdf.close", { name: x.file.name })} onClick={() => close(i)}>✕</button>
          </div>
        ))}
        <button className="pdftab add" onClick={pick} aria-label={tr("pdf.open")} data-testid="pdf-open-tab">+</button>
      </div>

      {tab && (
        <div className="pdfbar" role="toolbar" aria-label={tr("pdf.tools")} data-testid="pdf-bar">
          <div className="grp read">{panelBtn("contents", "☰", tr("pdf.contents"))}{panelBtn("search", "🔍", tr("pdf.search"))}</div>
          <div className="grp read">
            <button className="pdfbtn sq" disabled={!tab.doc} onClick={() => patch(on, { zoom: zoomStep(tab.zoom, -1) })} aria-label={tr("pdf.zoom_out")}>−</button>
            <span className="zoom" data-testid="pdf-zoom">{tab.zoom} %</span>
            <button className="pdfbtn sq" disabled={!tab.doc} onClick={() => patch(on, { zoom: zoomStep(tab.zoom, 1) })} aria-label={tr("pdf.zoom_in")}>+</button>
            <button className="pdfbtn phonehide" disabled={!tab.doc} onClick={() => patch(on, { turn: (tab.turn + 90) % 360 })} title={tr("pdf.rotate")}><span aria-hidden="true">⟲</span><span className="lbl">{tr("pdf.rotate")}</span></button>
            <button className={"pdfbtn phonehide" + (tab.two ? " on" : "")} aria-pressed={tab.two} disabled={!tab.doc} onClick={() => patch(on, { two: !tab.two })} title={tr("pdf.page_view")}><span aria-hidden="true">▭</span><span className="lbl">{tr("pdf.page_view")}</span></button>
          </div>
          <div className="grp phonehide read"><button className={"pdfbtn" + (reading ? " on" : "")} disabled={!tab.doc} onClick={readAloud} data-testid="pdf-read"><span aria-hidden="true">🔊</span><span className="lbl">{reading ? tr("pdf.stop_reading") : tr("pdf.read_aloud")}</span></button></div>
          <div className="grp">
            {toolBtn("highlight", "▍", tr("pdf.highlight"))}{toolBtn("draw", "✎", tr("pdf.draw"))}{toolBtn("erase", "⌫", tr("pdf.erase"))}{toolBtn("text", "T", tr("pdf.add_text"))}
            {(tool === "highlight" || tool === "draw") && (
              <span className="swatches" data-testid="pdf-colors">{COLORS[tool].map((c) => (
                <button key={c} className={"sw" + (color[tool] === c ? " on" : "")} style={{ background: c }} aria-label={tr("pdf.colour")} onClick={() => setColor({ ...color, [tool]: c })} />
              ))}</span>
            )}
          </div>
          <div className="grp">
            <button className="pdfbtn" disabled={!tab.doc?.fields.length} onClick={() => nextBox(tab)} data-testid="pdf-fill" title={tr("pdf.fill")}><span aria-hidden="true">☐</span><span className="lbl">{tr("pdf.fill")}</span></button>
            {toolBtn("sign", "✍", tr("pdf.sign"))}{toolBtn("note", "🗒", tr("pdf.note"))}
          </div>
          <div className="grp phonehide">
            <button className="pdfbtn" disabled={!tab.doc} onClick={ask} data-testid="pdf-ask" title={tr("pdf.ask_hint")}><span aria-hidden="true">✦</span><span className="lbl">{tr("pdf.ask")}</span></button>
            {panelBtn("organise", "⊞", tr("pdf.organise"))}{panelBtn("convert", "⇄", tr("pdf.convert"))}
          </div>
          <div className="grp end">
            <button className="pdfbtn save" disabled={!tab.doc || !!busy} onClick={save} data-testid="pdf-save" title="Ctrl + S"><span aria-hidden="true">💾</span><span className="lbl">{busy === "save" ? tr("pdf.saving") : tr("pdf.save")}</span></button>
            <More lang={lang} tab={tab} onPick={(k) => { if (k === "rotate") patch(on, { turn: (tab.turn + 90) % 360 }); else if (k === "read") readAloud(); else if (k === "ask") ask(); else if (k === "cover") setTool("cover"); else if (k === "check") setChecking(true); else setPanel(k as Panel); }} />
          </div>
        </div>
      )}

      {done && (
        <div className={"pdfdone" + (done.bad ? " bad" : "")} role="status" data-testid="pdf-done">
          <span>{done.bad ? "⚠ " : "✓ "}{done.text}</span>
          {done.id && <><button className="link" onClick={() => pdfOpenMade(done.id!, false)}>{tr("pdf.open_file")}</button><button className="link" onClick={() => pdfOpenMade(done.id!, true)}>{tr("pdf.show_folder")}</button></>}
          {done.notes && !libAsk && <button className="link" onClick={offerLibrary} data-testid="pdf-lib-offer">{tr("pdf.lib.offer")}</button>}
          <button className="link" onClick={() => setDone(null)} aria-label={tr("pdf.dismiss")}>✕</button>
        </div>
      )}
      {libAsk && tab && (
        <div className="pdflib" role="dialog" aria-labelledby="pdflib-t" data-testid="pdf-lib-ask">
          <b id="pdflib-t">📚 {tr("pdf.lib.title")}</b>
          {libAsk.libs.length ? <>
            <p>{tr(written(tab.notes) === 1 ? "pdf.lib.line.one" : "pdf.lib.line", { n: written(tab.notes), name: tab.file.name })}</p>
            <label>{tr("pdf.lib.which")} <select value={libAsk.pick} onChange={(e) => setLibAsk({ ...libAsk, pick: e.target.value })} data-testid="pdf-lib-pick">
              {libAsk.libs.map((l) => <option key={l.id} value={l.id}>{l.name}</option>)}
            </select></label>
            <div className="row">
              <button className="gold mini" disabled={!!busy} onClick={addToLibrary} data-testid="pdf-lib-add">{busy === "library" ? tr("pdf.lib.adding") : tr("pdf.lib.add")}</button>
              <button className="link" onClick={() => setLibAsk(null)}>{tr("pdf.lib.not_now")}</button>
            </div>
          </> : <div className="row"><p>{tr("pdf.lib.none")}</p><button className="link" onClick={() => setLibAsk(null)}>{tr("pdf.dismiss")}</button></div>}
        </div>
      )}
      {spot && tab && (spot === "finding" || spot.id === tab.file.id) && (
        <div className="pdfspot" role="dialog" data-testid="sg-spot">
          {spot === "finding" ? <span className="mute">{tr("sg.finding")}</span> : <>
            <span className="grow">✍ {tr("sg.found", { p: spot.page + 1, word: spot.label })}</span>
            <button className="gold mini" onClick={putThere} data-testid="sg-put">{tr("sg.put")}</button>
            <button className="link" onClick={() => setSpot(null)} data-testid="sg-myself">{tr("sg.myself")}</button>
          </>}
        </div>
      )}
      {tab?.doc && tab.marks.some((m) => m.kind === "sign") && (
        <label className="pdfsigntick small" data-testid="sg-tick">
          <input type="checkbox" checked={!!tab.recordPage} onChange={(e) => patch(on, { recordPage: e.target.checked })} />
          <span>{tr("sg.record_tick")}</span><span className="mute">{tr("sg.record_tick_hint")}</span>
        </label>
      )}
      {tab?.doc?.signed && <SignedLine key={tab.file.id} lang={lang} tab={tab} openSigned={openSigned} />}
      {checking && <CheckPdfs lang={lang} onClose={() => setChecking(false)} />}
      {tab?.restored && (
        <div className="pdfrestored" data-testid="pdf-restored">
          {tr("pdf.restored", { when: tab.saved ? tab.saved.slice(0, 10).split("-").reverse().join("-") : "", what: tab.restored.map(([k, n]) => tr(n === 1 ? `pdf.count.${k}.one` : `pdf.count.${k}`, { n })).join(", ") })}
          <button className="link" onClick={() => patch(on, { restored: null })} aria-label={tr("pdf.dismiss")}>✕</button>
        </div>
      )}

      {!tab ? (
        <div className="pdfempty card" data-testid="pdf-empty">
          <h2>{tr("pdf.empty_title")}</h2>
          <p className="mute">{tr("pdf.empty_line")}</p>
          <div className="row"><button className="gold" onClick={pick} data-testid="pdf-open">{tr("pdf.open")}</button><button className="ghost" onClick={() => setChecking(true)} data-testid="sg-check-open">🔍 {tr("sg.check")}</button></div>
          <p className="mute small">{tr("pdf.private")}</p>
        </div>
      ) : tab.error ? (
        <div className="pdfempty card" role="alert"><h2>{tr("pdf.cant_open", { name: tab.file.name })}</h2><p className="mute">{errText({ ok: false, refused: tab.error })}</p></div>
      ) : !tab.doc ? (
        <div className="pdfempty card"><p className="mute">{tr("pdf.opening", { name: tab.file.name })}</p></div>
      ) : (
        <div className={"pdfbody" + (panel ? " withpanel" : "")}>
          {panel && <Side lang={lang} tab={tab} panel={panel} color={color} onClose={() => setPanel("")}
            go={(p) => { setPage(p); document.getElementById(`pdfp-${p}`)?.scrollIntoView({ block: "start" }); }}
            place={(kind, payload) => { setTool(kind); signRef.current = payload; }} setDone={setDone} onHits={(h) => setHits((m) => ({ ...m, [tab.file.id]: h }))} />}
          <Pages lang={lang} tab={tab} tool={tool} color={color} narrow={narrow} sign={signRef} readPages={(ps) => pageLayouts(tab.file.id, ps)}
            onPage={setPage} onZoom={(z) => patch(on, { zoom: z, fit: false })} onFill={(n, v) => patch(on, { fills: { ...tab.fills, [n]: v } })}
            onChange={changed} afterPlace={() => setTool("")} hits={hits[tab.file.id] ?? []} onOpenModels={onOpenModels} />
        </div>
      )}
      {tab?.doc && <div className="pdfstatus small mute" data-testid="pdf-status">{tr("pdf.status", { p: page + 1, n: tab.doc.pages.length })}</div>}
    </section>
  );

  function nextBox(x: Tab) {
    const empty = x.doc?.fields.find((f) => !(x.fills[f.name] ?? "").trim()) ?? x.doc?.fields[0];
    if (!empty) return;
    const el = document.querySelector<HTMLInputElement>(`[data-field="${CSS.escape(empty.name)}"]`);
    el?.scrollIntoView({ block: "center" });
    el?.focus();
  }
}

const signRef = { current: "" as string };
const openTabs: { tabs: Tab[]; on: number } = { tabs: [], on: 0 };
const baseName = (p: string) => p.split(/[\\/]/).pop() ?? p;

/** ⋯: what doesn't fit on a phone, and Cover-and-retype. */
function More({ lang, tab, onPick }: { lang: Lang; tab: Tab; onPick: (k: string) => void }) {
  const [openM, setOpenM] = useState(false);
  const items: [string, Key][] = [["read", "pdf.read_aloud"], ["rotate", "pdf.rotate"], ["ask", "pdf.ask"], ["organise", "pdf.organise"], ["convert", "pdf.convert"], ["contents", "pdf.contents"], ["search", "pdf.search"], ["cover", "pdf.cover"], ["check", "sg.check"]];
  return (
    <span className="more">
      <button className="pdfbtn sq" aria-haspopup="menu" aria-expanded={openM} disabled={!tab.doc} onClick={() => setOpenM(!openM)} aria-label={t(lang, "pdf.more")} data-testid="pdf-more">⋯</button>
      {openM && <span className="menu" role="menu">{items.map(([k, key]) => <button key={k} role="menuitem" className={"mi " + k} onClick={() => { setOpenM(false); onPick(k); }}>{t(lang, key)}</button>)}</span>}
    </span>
  );
}

/** The pages: pictures from PDFium, Ali's marks drawn over them in the same points they are saved in. */
function Pages({ lang, tab, tool, color, narrow, sign, readPages, onPage, onZoom, onFill, onChange, afterPlace, hits, onOpenModels }: {
  lang: Lang; tab: Tab; tool: Tool; color: Record<string, string>; narrow: boolean; sign: { current: string };
  readPages: (ps: number[]) => Promise<Record<number, PageLayout>>;
  onPage: (p: number) => void; onZoom: (z: number) => void; onFill: (n: string, v: string) => void;
  onChange: (notes: Note[], marks: Mark[]) => void; afterPlace: () => void; hits: Hit[]; onOpenModels?: () => void;
}) {
  const doc = tab.doc!;
  const k = (tab.zoom / 100) * PT;
  const scale = Math.min(4, Math.round(k * (window.devicePixelRatio || 1) * 4) / 4);
  const [imgs, setImgs] = useState<Record<string, string>>({});
  const [seen, setSeen] = useState<number[]>([0, 1, 2]);
  const [drag, setDrag] = useState<{ page: number; a: number[]; b: number[]; pts: number[][] } | null>(null);
  const [typing, setTyping] = useState<{ page: number; at: number[]; kind: "text" | "cover" } | null>(null);
  const [editing, setEditing] = useState<string | null>(null);
  // SD2: a signature being moved or resized (its rect follows the pointer; kept when the pointer lifts)
  const [grab, setGrab] = useState<{ id: string; page: number; size: boolean; from: number[]; r0: number[]; r: number[] } | null>(null);
  const [heights, setHeights] = useState<Record<string, number>>({});
  const wrap = useRef<HTMLDivElement>(null);
  const asked = useRef(new Set<string>());
  // U7 handwriting: the last stroke (so the next one joins the same writing), the latest tab (for answers that
  // come back later), and whether a reading is on its way (one at a time)
  const lastStroke = useRef<{ id: string; at: number } | null>(null);
  const latest = useRef(tab); latest.current = tab;
  const inkReading = useRef(false);
  const [inkTry, setInkTry] = useState(0);
  // HS2 + HS5: what each ink shows now (Reading… / Couldn't read / Waiting for the Photos model), decided in inkState.ts
  const [live, setLiveMap] = useState<LiveMap>({});
  const liveNow = useRef(live); liveNow.current = live;
  const putLive = (id: string, l: Parameters<typeof setLive>[2]) => setLiveMap((v) => (liveNow.current = setLive(v, id, l)));
  // a reading that did not happen (AI busy, engine starting) is tried again by itself (ink.ts inkRetryMs)
  const inkFails = useRef(0);
  const inkAgain = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => () => { if (inkAgain.current) clearTimeout(inkAgain.current); }, []);
  useEffect(() => {
    if (inkReading.current || drag) return;
    const pick = nextToRead(tab.marks, tab.notes, live, Date.now());
    // Task 12 reads sentences page by page: wait until this page's are in, so the note finds its sentence
    if (!pick || !doc.layout[pick.m.page]) return;
    const { m, asked } = pick;
    const wait = setTimeout(async () => {
      inkReading.current = true;
      putLive(m.id, { s: "reading", asked }); // HS-U1: the grey "Reading…" tag
      let text = "", err: string | null = null;
      try { text = await pdfReadInk(await inkPng(m)); } catch (e) { err = String(e); }
      inkReading.current = false;
      const o = inkOutcome(err, asked, inkFails.current, Date.now());
      inkFails.current = o.retryMs !== null ? inkFails.current + 1 : 0;
      const now = latest.current;
      if (!now.marks.some((x) => x.id === m.id)) { putLive(m.id, null); return; } // erased while it was read
      if (!now.marks.some((x) => x.id === m.id && x.strokes?.length === m.strokes?.length)) { putLive(m.id, { s: "queued", asked }); return; } // strokes added meanwhile: read again
      putLive(m.id, o.live);
      if (o.retryMs !== null) { if (inkAgain.current) clearTimeout(inkAgain.current); inkAgain.current = setTimeout(() => setInkTry((n) => n + 1), o.retryMs); return; }
      if (o.live?.s === "model_off") { getView().then((v) => { offKey.current = photosKey(v); }).catch(() => {}); return; }
      if (!o.read) return;
      const marks = now.marks.map((x) => (x.id === m.id ? { ...x, read: o.read } : x));
      const s = o.card ? sentenceNear(doc.layout[m.page] ?? undefined, markBox(m)) : null;
      if (!s) { onChange(now.notes, marks); return; }
      const anchor = await makeAnchor(doc.layout, m.page, s.start, s.end);
      const n: Note = { id: newId("n"), text, ink: m.id, label: t(lang, "pdf.handwritten", { d: today() }), anchor, where: { page: m.page, start: s.start, end: s.end, how: "same" } };
      onChange([...now.notes, n], marks);
    }, Date.now() - (lastStroke.current?.at ?? 0) < JOIN_WAIT ? JOIN_WAIT : 300);
    return () => clearTimeout(wait);
  }, [tab.marks, tab.notes, drag, inkTry, doc.layout, live]);
  // HS-U3: while ink waits for the Photos model, look at the Models desk now and then (it loads nothing); when a
  // Photos model has come on since, the waiting ink is read by itself
  const offKey = useRef<string | null>(null);
  const anyOff = Object.values(live).some((l) => l.s === "model_off");
  useEffect(() => {
    if (!anyOff) { offKey.current = null; return; }
    const look = () => getView().then((v) => {
      const key = photosKey(v);
      if (offKey.current === null) offKey.current = key;
      else if (modelCameOn(offKey.current, key)) { offKey.current = null; setLiveMap((l) => (liveNow.current = modelOn(l))); }
    }).catch(() => {});
    const iv = setInterval(look, 8000);
    return () => clearInterval(iv);
  }, [anyOff]);
  // HS-U2 Type it: an empty card beside the same sentence, linked to the ink (marked "typed": Ali typed it, not the AI)
  async function typeIt(m: Mark) {
    const L = await layoutOf(m.page);
    const s = sentenceNear(L, markBox(m));
    putLive(m.id, null);
    const marks = latest.current.marks.map((x) => (x.id === m.id ? { ...x, read: "typed" as const } : x));
    if (!s) { onChange(latest.current.notes, marks); return; }
    const anchor = await makeAnchor(doc.layout.map((x, i) => (i === m.page ? L! : x)), m.page, s.start, s.end);
    const n: Note = { id: newId("n"), text: "", ink: m.id, label: t(lang, "pdf.handwritten", { d: today() }), anchor, where: { page: m.page, start: s.start, end: s.end, how: "same" } };
    onChange([...latest.current.notes, n], marks);
    setEditing(n.id);
  }
  const askRead = (m: Mark) => { inkFails.current = 0; setLiveMap((l) => (liveNow.current = ask(l, m, latest.current.notes))); };
  // HS-U5: the ink's menu (right-click; long-press on a phone)
  const [menu, setMenu] = useState<{ id: string; page: number; at: number[] } | null>(null);
  const press = useRef<{ timer: ReturnType<typeof setTimeout>; x: number; y: number } | null>(null);
  const endPress = () => { if (press.current) { clearTimeout(press.current.timer); press.current = null; } };
  useEffect(() => {
    if (!menu) return;
    const away = (e: PointerEvent) => { if (!(e.target as HTMLElement).closest?.(".inkmenu")) setMenu(null); };
    const esc = (e: KeyboardEvent) => { if (e.key === "Escape") setMenu(null); };
    document.addEventListener("pointerdown", away);
    document.addEventListener("keydown", esc);
    return () => { document.removeEventListener("pointerdown", away); document.removeEventListener("keydown", esc); };
  }, [menu]);
  function openMenu(e: React.MouseEvent, p: number) {
    const q = at(e as unknown as React.PointerEvent, p);
    const m = inkAt(tab.marks, p, q[0], q[1], Math.max(6, 10 / k));
    if (!m) return; // not on ink: the usual menu
    e.preventDefault();
    setMenu({ id: m.id, page: p, at: q });
  }

  useEffect(() => {
    const el = wrap.current;
    // at most 100 %; smaller when the page and its notes' margin would not fit side by side (N5: notes never cover the text)
    const room = el ? el.clientWidth - 28 - (tab.notes.length && !narrow ? 240 : 0) : 0;
    if (tab.fit && el && doc.pages[0]) onZoom(Math.max(25, Math.min(100, Math.floor((room / (doc.pages[0].w * PT)) * 100))));
  }, [tab.fit]);

  // Task 12: the sentences of the pages near the screen are read first, then the rest while Ali reads
  const reading = useRef(false);
  const failed = useRef(new Set<number>());
  const [more, setMore] = useState(0);
  useEffect(() => {
    if (reading.current) return;
    const next = layoutToRead(doc.layout, seen, failed.current);
    if (!next.length) return;
    reading.current = true;
    readPages(next).then((got) => { for (const p of next) if (!got[p]) failed.current.add(p); })
      .finally(() => { reading.current = false; setMore((m) => m + 1); });
  }, [doc.layout, seen, more]);
  const layoutOf = async (p: number): Promise<PageLayout | undefined> => doc.layout[p] ?? (await readPages([p]))[p];

  // only the pages near the screen are drawn
  useEffect(() => {
    for (const p of seen) {
      const key = `${tab.file.id}:${p}@${scale}`;
      if (p >= doc.pages.length || imgs[key] || asked.current.has(key)) continue;
      asked.current.add(key);
      pdfCall<Rendered & Answer>("render", [tab.file.id], { page: p, scale }).then((r) => { if (r.ok) setImgs((m) => ({ ...m, [key]: r.img })); }).catch(() => {});
    }
  }, [seen, scale, tab.file.id]);

  function onScroll() {
    const el = wrap.current;
    if (!el) return;
    const tops = Array.from(el.querySelectorAll<HTMLElement>(".pdfpage")).map((p) => p.offsetTop);
    const y = el.scrollTop + 40;
    let cur = 0;
    tops.forEach((tp, i) => { if (tp <= y) cur = i; });
    onPage(cur);
    setSeen((s) => { const want = [cur - 1, cur, cur + 1, cur + 2].filter((p) => p >= 0); return want.every((p) => s.includes(p)) ? s : want; });
  }
  useEffect(() => {
    const el = wrap.current;
    if (!el) return;
    const wheel = (e: WheelEvent) => { if (e.ctrlKey) { e.preventDefault(); onZoom(zoomStep(tab.zoom, e.deltaY < 0 ? 1 : -1)); } };
    el.addEventListener("wheel", wheel, { passive: false });
    return () => el.removeEventListener("wheel", wheel);
  });

  /** A pointer on a page → points, top-left of the page as seen (the view may be turned by Rotate). */
  function at(e: React.PointerEvent, p: number): number[] {
    const host = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const cx = host.left + host.width / 2, cy = host.top + host.height / 2;
    const a = (-tab.turn * Math.PI) / 180;
    const dx = e.clientX - cx, dy = e.clientY - cy;
    const ux = dx * Math.cos(a) - dy * Math.sin(a), uy = dx * Math.sin(a) + dy * Math.cos(a);
    const { w, h } = doc.pages[p];
    return [Math.round((ux / k + w / 2) * 100) / 100, Math.round((uy / k + h / 2) * 100) / 100];
  }

  async function down(e: React.PointerEvent, p: number) {
    endPress();
    if (e.pointerType === "touch") { // HS-U5 on a phone: hold a finger on ink → its menu
      const q = at(e, p), m = inkAt(tab.marks, p, q[0], q[1], Math.max(8, 14 / k));
      if (m) press.current = { x: e.clientX, y: e.clientY, timer: setTimeout(() => { press.current = null; setDrag(null); setMenu({ id: m.id, page: p, at: q }); }, 550) };
    }
    if ((tool === "" || tool === "sign") && !typing) { // SD2: drag a signature to move it, its corner to resize it
      const q = at(e, p), tol = Math.max(6, 12 / k);
      const m = [...tab.marks].reverse().find((x) => x.page === p && x.kind === "sign" && x.rect && (inside(x.rect, q[0], q[1]) || onCorner(x.rect, q[0], q[1], tol)));
      if (m?.rect) {
        (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
        setGrab({ id: m.id, page: p, size: onCorner(m.rect, q[0], q[1], tol), from: q, r0: m.rect, r: m.rect });
        return;
      }
    }
    if (!tool || typing) return;
    const pt = at(e, p);
    if (tool === "erase") {
      const m = markAt(tab.marks, p, pt[0], pt[1]);
      if (m) { const d = dropInk(tab.notes, tab.marks, m.id); onChange(d.notes, d.marks); }
      return;
    }
    if (tool === "text") { setTyping({ page: p, at: pt, kind: "text" }); return; }
    if (tool === "sign" || tool === "stamp") {
      if (!sign.current) return;
      const m: Mark = tool === "sign"
        ? { id: newId("s"), kind: "sign", page: p, color: "#1d4ed8", img: sign.current, rect: [pt[0] - 70, pt[1] - 22, pt[0] + 70, pt[1] + 22] }
        : { id: newId("st"), kind: "stamp", page: p, color: "#b91c1c", text: sign.current, size: 14, rect: [pt[0] - 75, pt[1] - 18, pt[0] + 75, pt[1] + 18] };
      onChange(tab.notes, [...tab.marks, m]);
      afterPlace();
      return;
    }
    if (tool === "note") {
      const L = await layoutOf(p); // a page not read yet is read first: the same sentence as if it had been
      const s = sentenceAt(L, pt[0], pt[1]);
      if (!s) return;
      const have = tab.notes.find((n) => n.where?.page === p && n.where.start === s.start);
      if (have) { setEditing(have.id); return; }
      const anchor = await makeAnchor(doc.layout.map((x, i) => (i === p ? L! : x)), p, s.start, s.end);
      const n: Note = { id: newId("n"), text: "", label: t(lang, "pdf.typed", { d: today() }), anchor, where: { page: p, start: s.start, end: s.end, how: "same" } };
      onChange([...tab.notes, n], tab.marks);
      setEditing(n.id);
      return;
    }
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    setDrag({ page: p, a: pt, b: pt, pts: [pt] });
  }
  function move(e: React.PointerEvent, p: number) {
    if (press.current && Math.hypot(e.clientX - press.current.x, e.clientY - press.current.y) > 8) endPress();
    if (grab && grab.page === p) {
      const q = at(e, p), { w, h } = doc.pages[p];
      const dx = q[0] - grab.from[0], dy = q[1] - grab.from[1];
      setGrab({ ...grab, r: grab.size ? sizeRect(grab.r0, dx, w, h) : moveRect(grab.r0, dx, dy, w, h) });
      return;
    }
    if (!drag || drag.page !== p) return;
    const pt = at(e, p);
    setDrag({ ...drag, b: pt, pts: tool === "draw" ? [...drag.pts, pt] : drag.pts });
  }
  async function up() {
    endPress();
    if (grab) {
      const g = grab;
      setGrab(null);
      if (g.r.some((v, i) => v !== g.r0[i])) onChange(tab.notes, tab.marks.map((m) => (m.id === g.id ? { ...m, rect: g.r } : m)));
      return;
    }
    if (!drag) return;
    const r = box(drag.a, drag.b);
    if (tool === "highlight" && (r[2] - r[0] > 2)) {
      setDrag(null);
      const L = await layoutOf(drag.page); // follows the text lines even on a page not read yet
      onChange(tab.notes, [...tab.marks, { id: newId("h"), kind: "highlight", page: drag.page, color: color.highlight, rects: highlightRects(L, r[3] - r[1] < 4 ? [r[0], r[1] - 6, r[2], r[3] + 6] : r) }]);
      return;
    } else if (tool === "draw" && drag.pts.length > 1) {
      const r2 = addStroke(tab.marks, drag.page, color.draw, drag.pts, Date.now(), lastStroke.current, () => newId("i"));
      lastStroke.current = { id: r2.id, at: Date.now() };
      onChange(tab.notes, r2.marks);
    } else if (tool === "cover" && r[2] - r[0] > 4 && r[3] - r[1] > 4) {
      setTyping({ page: drag.page, at: [r[0], r[1], r[2], r[3]], kind: "cover" });
    }
    setDrag(null);
  }
  function typed(text: string) {
    if (!typing) return;
    const [x, y] = typing.at;
    if (typing.kind === "cover") {
      onChange(tab.notes, [...tab.marks, { id: newId("c"), kind: "cover", page: typing.page, color: "#111111", text, size: coverSize(text, typing.at), rect: typing.at }]);
    } else if (text.trim()) {
      onChange(tab.notes, [...tab.marks, { id: newId("t"), kind: "text", page: typing.page, color: "#111827", text, size: 11, rect: textRect(text, x, y) }]);
    }
    setTyping(null);
  }
  const setNote = (id: string, text: string) => onChange(tab.notes.map((n) => (n.id === id ? { ...n, text } : n)), tab.marks);
  const dropNote = (id: string) => { onChange(tab.notes.filter((n) => n.id !== id), tab.marks); setEditing(null); };

  const lost = tab.notes.filter((n) => n.where?.how === "lost");
  return (
    <div className={"pdfview" + (tab.two ? " two" : "") + (tool ? ` tool-${tool}` : "")} ref={wrap} onScroll={onScroll} data-testid="pdf-view">
      {lost.length > 0 && <div className="pdflost card small" data-testid="pdf-lost"><b>{t(lang, lost.length === 1 ? "pdf.lost_one" : "pdf.lost", { n: lost.length })}</b>{lost.map((n) => <p key={n.id}>🗒 {n.text} <span className="mute">“{n.anchor.quote.slice(0, 60)}”</span></p>)}</div>}
      {doc.pages.map((pg, p) => {
        const L = doc.layout[p];
        const notes = tab.notes.filter((n) => n.where?.page === p && n.where.how !== "lost");
        const placed = L && notes.length ? lane(L, notes, heights) : null;
        const laneW = notes.length && !narrow ? 230 : 0;
        const turned = tab.turn % 180 !== 0;
        const W = pg.w * k, H = pg.h * k;
        const img = imgs[`${tab.file.id}:${p}@${scale}`] ?? Object.entries(imgs).find(([kk]) => kk.startsWith(`${tab.file.id}:${p}@`))?.[1];
        const hl = hits.filter((h) => h.page === p);
        return (
          <div key={p} id={`pdfp-${p}`} className="pdfpagewrap" data-testid="pdf-page" data-read={L ? "1" : "0"}>
            <div className="pdfpagerow" style={{ minHeight: (turned ? W : H) + Math.max(0, (placed?.extra ?? 0) * k) }}>
              <div className="pdfpagebox" style={{ width: turned ? H : W, height: turned ? W : H }}>
                <div className="pdfpage" style={{ width: W, height: H, transform: `translate(-50%, -50%) rotate(${tab.turn}deg)` }}
                  onPointerDown={(e) => down(e, p)} onPointerMove={(e) => move(e, p)} onPointerUp={up} onPointerCancel={endPress} onContextMenu={(e) => openMenu(e, p)}>
                  {img ? <img src={img} alt={t(lang, "pdf.page_alt", { p: p + 1 })} draggable={false} /> : <div className="pdfloading mute small">{t(lang, "pdf.drawing_page")}</div>}
                  <svg className="pdfmarks" viewBox={`0 0 ${pg.w} ${pg.h}`} aria-hidden="true">
                    {hl.flatMap((h, i) => h.rects.map((r, j) => <rect key={`q${i}-${j}`} className="hit" x={r[0]} y={r[1]} width={r[2] - r[0]} height={r[3] - r[1]} />))}
                    {notes.map((n) => L?.sentences.find((s) => s.start === n.where!.start)?.rects.map((r, j) => <rect key={n.id + j} className="notesent" x={r[0]} y={r[1]} width={r[2] - r[0]} height={r[3] - r[1]} />))}
                    {tab.marks.filter((m) => m.page === p).map((m) => <MarkSvg key={m.id} m={grab?.id === m.id ? { ...m, rect: grab.r } : m} />)}
                    {(tool === "sign" || grab) && tab.marks.filter((m) => m.page === p && m.kind === "sign" && m.rect).map((m) => {
                      const r = grab?.id === m.id ? grab.r : m.rect!, hs = Math.max(5, 9 / k);
                      return <g key={"h" + m.id} className="signhandle"><rect x={r[0]} y={r[1]} width={r[2] - r[0]} height={r[3] - r[1]} /><rect className="corner" x={r[2] - hs / 2} y={r[3] - hs / 2} width={hs} height={hs} /></g>;
                    })}
                    {drag?.page === p && tool === "draw" && <polyline points={drag.pts.map((q) => q.join(",")).join(" ")} fill="none" stroke={color.draw} strokeWidth={1.6} strokeLinecap="round" strokeLinejoin="round" />}
                    {drag?.page === p && tool !== "draw" && (() => { const r = box(drag.a, drag.b); return <rect className="dragbox" x={r[0]} y={r[1]} width={r[2] - r[0]} height={r[3] - r[1]} />; })()}
                  </svg>
                  {doc.fields.filter((f) => f.page === p && f.type !== "box").map((f) => (
                    <input key={f.name} className="pdffield" data-field={f.name} aria-label={f.name} value={tab.fills[f.name] ?? ""} onChange={(e) => onFill(f.name, e.target.value)}
                      style={{ left: f.rect[0] * k, top: f.rect[1] * k, width: (f.rect[2] - f.rect[0]) * k, height: (f.rect[3] - f.rect[1]) * k, fontSize: Math.max(9, (f.rect[3] - f.rect[1]) * k * 0.6) }} />
                  ))}
                  {tab.marks.filter((m) => m.page === p && m.kind === "ink").map((m) => {
                    const v = inkView(m, tab.notes, live[m.id]);
                    if (!v.tag) return null;
                    const pl = tagPlace(m, pg.w);
                    return <InkTag key={"tag" + m.id} lang={lang} tag={v.tag} style={{ top: pl.top * k, left: pl.left !== undefined ? pl.left * k : undefined, right: pl.right !== undefined ? pl.right * k : undefined }}
                      onType={() => void typeIt(m)} onAgain={() => askRead(m)} onModels={() => onOpenModels?.()} />;
                  })}
                  {menu?.page === p && (() => {
                    const m = tab.marks.find((x) => x.id === menu.id);
                    if (!m) return null;
                    const v = inkView(m, tab.notes, live[m.id]);
                    return <InkMenu lang={lang} canTurn={v.canTurn} color={m.color} style={{ left: Math.max(4, Math.min(menu.at[0] * k, W - 214)), top: Math.max(4, Math.min(menu.at[1] * k + 6, H - 136)) }}
                      onColour={(c) => { onChange(tab.notes, recolour(tab.marks, m.id, c)); setMenu(null); }}
                      onTurn={() => { askRead(m); setMenu(null); }} onClose={() => setMenu(null)}
                      onErase={() => { const d = dropInk(tab.notes, tab.marks, m.id); onChange(d.notes, d.marks); putLive(m.id, null); setMenu(null); }} />;
                  })()}
                  {typing?.page === p && (
                    <TypeBox lang={lang} k={k} at={typing.at} cover={typing.kind === "cover"} onDone={typed} />
                  )}
                </div>
              </div>
              {placed && !narrow && (
                <div className="pdflane" style={{ width: laneW, height: H }} data-testid="pdf-lane">
                  {placed.cards.map((c) => {
                    const n = notes.find((x) => x.id === c.id)!;
                    return (
                      <NoteCard key={n.id} lang={lang} n={n} ink={tab.marks.find((x) => x.id === n.ink)} top={c.top * k} lineTo={(c.want - c.top) * k} editing={editing === n.id}
                        onEdit={() => setEditing(n.id)} onText={(v) => setNote(n.id, v)} onDone={() => setEditing(null)} onDrop={() => dropNote(n.id)}
                        onHeight={(h) => setHeights((m) => (Math.abs((m[n.id] ?? 0) - h / k) < 1 ? m : { ...m, [n.id]: h / k }))} />
                    );
                  })}
                </div>
              )}
            </div>
            {narrow && notes.length > 0 && (
              <div className="pdfunder" data-testid="pdf-under">
                {notes.map((n) => (
                  <div key={n.id}>
                    <p className="quote small mute">“{n.anchor.quote.slice(0, 90)}”</p>
                    <NoteCard lang={lang} n={n} ink={tab.marks.find((x) => x.id === n.ink)} editing={editing === n.id} onEdit={() => setEditing(n.id)} onText={(v) => setNote(n.id, v)} onDone={() => setEditing(null)} onDrop={() => dropNote(n.id)} />
                  </div>
                ))}
              </div>
            )}
            <div className="pdfpno small mute">{p + 1}</div>
          </div>
        );
      })}
    </div>
  );
}

const today = () => { const d = new Date(); return `${String(d.getDate()).padStart(2, "0")}-${String(d.getMonth() + 1).padStart(2, "0")}-${d.getFullYear()}`; };

function MarkSvg({ m }: { m: Mark }) {
  const r = m.rect ?? [0, 0, 0, 0];
  switch (m.kind) {
    case "highlight": return <g className="mk">{(m.rects ?? []).map((q, i) => <rect key={i} x={q[0]} y={q[1]} width={q[2] - q[0]} height={q[3] - q[1]} fill={m.color} opacity={0.38} style={{ mixBlendMode: "multiply" }} />)}</g>;
    case "ink": return <g className="mk">{(m.strokes ?? []).map((s, i) => <polyline key={i} points={s.map((q) => q.join(",")).join(" ")} fill="none" stroke={m.color} strokeWidth={m.width ?? 1.6} strokeLinecap="round" strokeLinejoin="round" />)}</g>;
    case "text": return <text className="mk" x={r[0] + 2} y={r[1] + (m.size ?? 11)} fontSize={m.size ?? 11} fill={m.color} style={{ whiteSpace: "pre" }}>{(m.text ?? "").split("\n").map((l, i) => <tspan key={i} x={r[0] + 2} dy={i ? (m.size ?? 11) * 1.35 : 0}>{l}</tspan>)}</text>;
    case "sign": return <image className="mk" href={m.img} x={r[0]} y={r[1]} width={r[2] - r[0]} height={r[3] - r[1]} preserveAspectRatio="xMidYMid meet" />;
    case "stamp": return <g className="mk" transform={`rotate(-6 ${(r[0] + r[2]) / 2} ${(r[1] + r[3]) / 2})`}><rect x={r[0]} y={r[1]} width={r[2] - r[0]} height={r[3] - r[1]} fill="none" stroke={m.color} strokeWidth={2} rx={4} /><text x={(r[0] + r[2]) / 2} y={(r[1] + r[3]) / 2 + (m.size ?? 14) / 3} fontSize={m.size ?? 14} fill={m.color} textAnchor="middle" fontWeight={700}>{m.text}</text></g>;
    case "cover": return <g className="mk"><rect x={r[0]} y={r[1]} width={r[2] - r[0]} height={r[3] - r[1]} fill="#fff" /><text x={r[0] + 1} y={r[3] - (r[3] - r[1] - (m.size ?? 11)) / 2 - 1} fontSize={m.size ?? 11} fill={m.color}>{m.text}</text></g>;
    default: return <rect className="mk" x={r[0]} y={r[1]} width={r[2] - r[0]} height={r[3] - r[1]} fill="none" stroke={m.color} strokeWidth={1.5} />;
  }
}

function TypeBox({ lang, k, at, cover, onDone }: { lang: Lang; k: number; at: number[]; cover: boolean; onDone: (s: string) => void }) {
  const [v, setV] = useState("");
  const style = cover ? { left: at[0] * k, top: at[1] * k, width: (at[2] - at[0]) * k, minHeight: (at[3] - at[1]) * k } : { left: at[0] * k, top: at[1] * k };
  return (
    <div className="pdftype" style={style} onPointerDown={(e) => e.stopPropagation()} data-testid="pdf-type">
      <textarea autoFocus dir="auto" value={v} placeholder={t(lang, cover ? "pdf.cover_hint" : "pdf.text_hint")} onChange={(e) => setV(e.target.value)}
        onKeyDown={(e) => { if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); onDone(v); } if (e.key === "Escape") onDone(""); }} />
      <div className="row"><button className="gold mini" onClick={() => onDone(v)}>{t(lang, "pdf.place")}</button><button className="ghost mini" onClick={() => onDone("")}>{t(lang, "pdf.cancel")}</button></div>
    </div>
  );
}

function NoteCard({ lang, n, ink, top, lineTo, editing, onEdit, onText, onDone, onDrop, onHeight }: {
  lang: Lang; n: Note; ink?: Mark; top?: number; lineTo?: number; editing: boolean; onEdit: () => void; onText: (v: string) => void; onDone: () => void; onDrop: () => void; onHeight?: (h: number) => void;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const [see, setSee] = useState(false);
  useEffect(() => { if (ref.current && onHeight) onHeight(ref.current.offsetHeight); });
  return (
    <div ref={ref} className={"pdfnote" + (editing ? " edit" : "")} style={top !== undefined ? { top } : undefined} data-testid="pdf-note">
      {lineTo !== undefined && <span className="tie" style={{ top: Math.min(14, 14 + lineTo), height: Math.abs(lineTo) + 1 }} aria-hidden="true" />}
      <div className="lbl small mute">{n.label}</div>
      {editing
        ? <><textarea autoFocus dir="auto" value={n.text} placeholder={t(lang, "pdf.note_hint")} onChange={(e) => onText(e.target.value)} onKeyDown={(e) => { if (e.key === "Escape") onDone(); }} />
            <div className="row"><button className="gold mini" onClick={onDone}>{t(lang, "pdf.done")}</button><button className="ghost mini coralbtn" onClick={onDrop}>{t(lang, "pdf.delete_note")}</button></div></>
        : <button className="notetext" dir="auto" onClick={onEdit}>{n.text || <span className="mute">{t(lang, "pdf.note_hint")}</span>}</button>}
      {n.ink && <>
        {ink?.read !== "typed" && <div className="small mute">{t(lang, "pdf.hand_check")}</div>}
        {ink && <button className="link small" onClick={() => setSee(!see)} data-testid="pdf-see-ink">{t(lang, see ? "pdf.hide_hand" : "pdf.see_hand")}</button>}
        {see && ink && <img className="inkpic" alt={t(lang, "pdf.my_hand")} src={"data:image/svg+xml;utf8," + encodeURIComponent(inkSvg(ink, 40).svg)} />}
      </>}
    </div>
  );
}

/** The side panel: Contents, Search, Sign, Organise, Convert. */
function Side({ lang, tab, panel, onClose, go, place, setDone, onHits }: {
  lang: Lang; tab: Tab; panel: Panel; color: Record<string, string>; onClose: () => void; go: (p: number) => void;
  place: (kind: Tool, payload: string) => void; setDone: (d: Done | null) => void; onHits: (h: Hit[]) => void;
}) {
  const tr = (k: string, v?: Record<string, string | number>) => t(lang, k as Key, v);
  const title: Record<string, Key> = { contents: "pdf.contents", search: "pdf.search", sign: "pdf.sign", organise: "pdf.organise", convert: "pdf.convert" };
  return (
    <aside className="pdfside card" data-testid={`pdf-panel-${panel}`}>
      <div className="row"><h3 className="grow">{tr(title[panel])}</h3><button className="link" onClick={onClose} aria-label={tr("pdf.dismiss")}>✕</button></div>
      {panel === "contents" && (tab.doc!.toc.length
        ? <ul className="toc">{tab.doc!.toc.map((x, i) => <li key={i} style={{ paddingInlineStart: x.level * 12 }}><button className="link" onClick={() => go(x.page)}>{x.title}</button> <span className="mute small">{x.page + 1}</span></li>)}</ul>
        : <p className="mute small">{tr("pdf.no_contents")}</p>)}
      {panel === "search" && <SearchPanel lang={lang} tab={tab} go={go} onHits={onHits} />}
      {panel === "sign" && <SignPanel lang={lang} place={place} />}
      {panel === "organise" && <Organise lang={lang} tab={tab} setDone={setDone} />}
      {panel === "convert" && <Convert lang={lang} tab={tab} setDone={setDone} />}
    </aside>
  );
}

function SearchPanel({ lang, tab, go, onHits }: { lang: Lang; tab: Tab; go: (p: number) => void; onHits: (h: Hit[]) => void }) {
  const [q, setQ] = useState("");
  const [hits, setHits] = useState<Hit[] | null>(null);
  async function find() {
    const r = await pdfCall<{ ok: boolean; hits: Hit[] }>("search", [tab.file.id], { q }).catch(() => ({ ok: false, hits: [] }));
    setHits(r.hits);
    onHits(r.hits);
    if (r.hits[0]) go(r.hits[0].page);
  }
  return (
    <div className="col">
      <form className="row" onSubmit={(e) => { e.preventDefault(); find(); }}>
        <input id="pdfq" className="grow field" dir="auto" value={q} onChange={(e) => setQ(e.target.value)} placeholder={t(lang, "pdf.search_hint")} data-testid="pdf-q" />
        <button className="gold mini" type="submit">{t(lang, "pdf.find")}</button>
      </form>
      {hits && <p className="small mute" data-testid="pdf-hits">{hits.length ? t(lang, "pdf.hits", { n: hits.length }) : t(lang, "pdf.hits_none")}</p>}
      <ul className="hits">{(hits ?? []).slice(0, 200).map((h, i) => <li key={i}><button className="link" dir="auto" onClick={() => go(h.page)}><span className="mute">p. {h.page + 1}</span> {h.text}</button></li>)}</ul>
    </div>
  );
}

/** SD1: make a signature three ways (draw, a photo of paper, typed), keep one or more (last used first), then tap
 *  the page. SD6: the law line. Plus the company stamp, as before. Kept on this laptop only (localStorage). */
function SignPanel({ lang, place }: { lang: Lang; place: (kind: Tool, payload: string) => void }) {
  const tr = (k: string, v?: Record<string, string | number>) => t(lang, k as Key, v);
  const cv = useRef<HTMLCanvasElement>(null);
  const [how, setHow] = useState<KeptSign["how"]>("draw");
  const [inked, setInked] = useState(false);
  const [made, setMade] = useState(""); // photo or typed: the picture ready to keep
  const [name, setName] = useState("");
  const [oops, setOops] = useState("");
  const [stamp, setStamp] = useState("");
  const last = useRef<number[] | null>(null);
  const [list, setList] = useState<KeptSign[]>(() => readSigns((k) => { try { return localStorage.getItem(k); } catch { return null; } }));
  const store = (l: KeptSign[]) => { setList(l); try { localStorage.setItem(SIGNS_KEY, JSON.stringify(l)); } catch { /* private mode: kept until the app closes */ } };
  const pos = (e: React.PointerEvent) => { const r = cv.current!.getBoundingClientRect(); return [(e.clientX - r.left) * (cv.current!.width / r.width), (e.clientY - r.top) * (cv.current!.height / r.height)]; };
  const draw = (e: React.PointerEvent) => {
    if (!last.current) return;
    const c = cv.current!.getContext("2d")!;
    const p = pos(e);
    c.strokeStyle = "#1d3a8a"; c.lineWidth = 3; c.lineCap = "round";
    c.beginPath(); c.moveTo(last.current[0], last.current[1]); c.lineTo(p[0], p[1]); c.stroke();
    last.current = p; setInked(true);
  };
  const clear = () => { cv.current?.getContext("2d")!.clearRect(0, 0, 420, 140); setInked(false); };
  function use(s: KeptSign) { store(used(list, s.id, Date.now())); place("sign", s.img); }
  function keepNew(img: string) {
    if (!isPicture(img)) { setOops(tr("sg.photo_none")); return; }
    const s: KeptSign = { id: newId("sig"), how, img, used: Date.now() };
    store(keep(list, s));
    place("sign", img);
    setMade(""); clear(); setName("");
  }
  function fromDrawing() {
    const c = cv.current!;
    const px = c.getContext("2d")!.getImageData(0, 0, c.width, c.height).data;
    const b = alphaBox(px, c.width, c.height);
    if (b) keepNew(crop(c, b));
  }
  async function fromPhoto(f: File | undefined) {
    setOops(""); setMade("");
    if (!f) return;
    try {
      const bmp = await createImageBitmap(f);
      const k = Math.min(1, 1200 / bmp.width);
      const c = document.createElement("canvas");
      c.width = Math.round(bmp.width * k); c.height = Math.round(bmp.height * k);
      const g = c.getContext("2d")!;
      g.drawImage(bmp, 0, 0, c.width, c.height);
      const im = g.getImageData(0, 0, c.width, c.height);
      const b = inkOnly(im.data, c.width, c.height);
      if (!b) { setOops(tr("sg.photo_none")); return; }
      g.putImageData(im, 0, 0);
      setMade(crop(c, b));
    } catch { setOops(tr("sg.photo_none")); }
  }
  useEffect(() => { // typed: the name drawn in a handwriting font
    if (how !== "type") return;
    if (!name.trim()) { setMade(""); return; }
    const c = document.createElement("canvas");
    c.width = 840; c.height = 220;
    const g = c.getContext("2d")!;
    g.font = `64px ${HAND_FONTS}`; g.fillStyle = "#1d3a8a"; g.textBaseline = "middle";
    g.fillText(name.trim().slice(0, 40), 20, 110, 800);
    const b = alphaBox(g.getImageData(0, 0, c.width, c.height).data, c.width, c.height);
    setMade(b ? crop(c, b) : "");
  }, [name, how]);
  return (
    <div className="col" data-testid="pdf-signpanel">
      <div className="signhow" role="tablist">
        {(["draw", "photo", "type"] as const).map((h) => (
          <button key={h} role="tab" aria-selected={how === h} className={"chip" + (how === h ? " on" : "")} onClick={() => { setHow(h); setMade(""); setOops(""); }} data-testid={`sg-how-${h}`}>{tr(`sg.how_${h}`)}</button>
        ))}
      </div>
      {how === "draw" && <>
        <p className="small mute">{tr("sg.draw_hint")}</p>
        <canvas ref={cv} className="signpad" width={420} height={140} data-testid="pdf-signpad"
          onPointerDown={(e) => { (e.target as HTMLElement).setPointerCapture(e.pointerId); last.current = pos(e); }} onPointerMove={draw} onPointerUp={() => { last.current = null; }} />
        <div className="row"><button className="gold mini" disabled={!inked} onClick={fromDrawing} data-testid="pdf-sign-use">{tr("sg.keep")}</button><button className="ghost mini" onClick={clear}>{tr("pdf.clear")}</button></div>
      </>}
      {how === "photo" && <>
        <p className="small mute">{tr("sg.photo_hint")}</p>
        <label className="ghost mini filepick">{tr("sg.photo_pick")}<input type="file" accept="image/png,image/jpeg" hidden onChange={(e) => void fromPhoto(e.target.files?.[0])} data-testid="sg-photo" /></label>
      </>}
      {how === "type" && <>
        <p className="small mute">{tr("sg.type_hint")}</p>
        <input className="field" dir="auto" value={name} onChange={(e) => setName(e.target.value.slice(0, 40))} placeholder={tr("sg.type_ph")} data-testid="sg-type" />
      </>}
      {oops && <p className="small bad" role="alert">{oops}</p>}
      {made && how !== "draw" && <div className="signmade"><img src={made} alt="" /><button className="gold mini" onClick={() => keepNew(made)} data-testid="sg-keep">{tr("sg.keep")}</button></div>}
      <h3>{tr("sg.kept")}</h3>
      {list.length ? <div className="signlist" data-testid="sg-list">{list.map((x) => (
        <div key={x.id} className="savedsign">
          <button className="grow" onClick={() => use(x)} aria-label={tr("sg.use")}><img src={x.img} alt="" /><span className="small">{tr(`sg.how_${x.how}`)}</span></button>
          <button className="link" onClick={() => { if (window.confirm(tr("sg.forget_ask"))) store(drop(list, x.id)); }} aria-label={tr("sg.forget")}>✕</button>
        </div>
      ))}</div> : <p className="small mute">{tr("sg.none_kept")}</p>}
      <p className="small mute">{tr("sg.phone")}</p>
      <p className="signlaw small" data-testid="sg-law">⚖ {tr("sg.law")}</p>
      <h3>{tr("pdf.stamp")}</h3>
      <div className="row"><input className="grow field" dir="auto" value={stamp} onChange={(e) => setStamp(e.target.value.slice(0, 40))} placeholder={tr("pdf.stamp_hint")} data-testid="pdf-stamp" />
        <button className="gold mini" disabled={!stamp.trim()} onClick={() => place("stamp", stamp.trim())}>{tr("pdf.place")}</button></div>
    </div>
  );
}

/** The part of a canvas inside box b (with a little room around), as a PNG. */
function crop(c: HTMLCanvasElement, b: number[]): string {
  const pad = 6;
  const x = Math.max(0, b[0] - pad), y = Math.max(0, b[1] - pad), w = Math.min(c.width, b[2] + pad) - x, h = Math.min(c.height, b[3] + pad) - y;
  const o = document.createElement("canvas");
  o.width = w; o.height = h;
  o.getContext("2d")!.drawImage(c, x, y, w, h, 0, 0, w, h);
  return o.toDataURL("image/png");
}

/** SD4: the line at the top of a PDF signed in this app: green "Same as signed" or coral "Changed after signing:
 *  page N", the signed copy one click away, and the signing record. */
function SignedLine({ lang, tab, openSigned }: { lang: Lang; tab: Tab; openSigned: (id: string, name: string) => void }) {
  const tr = (k: string, v?: Record<string, string | number>) => t(lang, k as Key, v);
  const s = tab.doc!.signed!;
  const v = verdict(s);
  const [rec, setRec] = useState<RecordView | null | "none">(null);
  let text = tr(v.key, v.vars);
  if (s.state === "changed" && s.pages_changed?.length && s.pages_added) text += tr("sg.and_added", { added: s.pages_added });
  if (s.state === "changed" && s.pages_changed?.length && s.pages_removed) text += tr("sg.and_removed", { removed: s.pages_removed });
  async function showRecord() {
    if (rec) { setRec(null); return; }
    const r = await pdfCall<Answer & { record: RecordView | null }>("sign_record", [tab.file.id]).catch(() => ({ ok: false, record: null }));
    setRec(r.record ?? "none");
  }
  const other = s.record?.id && s.record.id !== tab.file.id;
  return (
    <div className={"signedline " + v.tone} role="status" data-testid="sg-line" data-state={s.state}>
      <div className="row">
        <span className="grow">{text}</span>
        {other && <button className="link" onClick={() => openSigned(s.record!.id!, s.record!.name)} data-testid="sg-open-signed">{tr("sg.open_signed")}</button>}
        {s.state !== "trail_broken" && <button className="link" onClick={showRecord} data-testid="sg-record">{tr("sg.record")}</button>}
      </div>
      {rec === "none" && <p className="small mute">{tr("sg.record_none")}</p>}
      {rec && rec !== "none" && <RecordTable lang={lang} rec={rec} />}
    </div>
  );
}
interface RecordView { name: string; pages_total: number; lines: { n: number; at: string; what: string; who: string; pages: number[] }[] }
function RecordTable({ lang, rec }: { lang: Lang; rec: RecordView }) {
  const tr = (k: string) => t(lang, k as Key);
  return (
    <table className="signrec small" data-testid="sg-record-table">
      <thead><tr><th>{tr("sg.col_when")}</th><th>{tr("sg.col_what")}</th><th>{tr("sg.col_who")}</th><th>{tr("sg.col_pages")}</th></tr></thead>
      <tbody>{rec.lines.map((l) => <tr key={l.n}><td>{l.at.slice(0, 16).replace("T", " ")}</td><td>{tr(`sg.what.${l.what}`)}</td><td dir="auto">{l.who}</td><td>{l.pages.join(", ") || "—"}</td></tr>)}</tbody>
    </table>
  );
}

/** SD5: PDF → Check PDFs: several files at once, each matched to the documents signed here. */
function CheckPdfs({ lang, onClose }: { lang: Lang; onClose: () => void }) {
  const tr = (k: string, v?: Record<string, string | number>) => t(lang, k as Key, v);
  const [busy, setBusy] = useState(0);
  const [rows, setRows] = useState<SignedState[]>([]);
  async function pickAndCheck() {
    const files = await pdfPick(true);
    if (!files.length) return;
    setBusy(files.length);
    const r = await pdfCall<Answer & { files?: SignedState[] }>("sign_check", files.map((f) => f.id)).catch((): Answer => ({ ok: false }));
    setBusy(0);
    const got = (r.files as SignedState[] | undefined) ?? files.map((f) => ({ name: f.name, state: "unreadable" as const }));
    setRows((old) => [...got, ...old.filter((o) => !got.some((g) => g.name === o.name))]); // newest first; a file checked again replaces its row
  }
  return (
    <div className="pdfcheck card" data-testid="sg-check">
      <div className="row"><h3 className="grow">🔍 {tr("sg.check")}</h3><button className="link" onClick={onClose} aria-label={tr("pdf.dismiss")}>✕</button></div>
      <p className="small mute">{tr("sg.check_hint")}</p>
      <div><button className="gold mini" disabled={!!busy} onClick={pickAndCheck} data-testid="sg-check-pick">{busy ? tr("sg.checking", { n: busy }) : tr("sg.check_pick")}</button></div>
      {rows.length > 0 && <ul className="checkrows">{rows.map((x, i) => {
        const v = verdict(x);
        return <li key={i} className={v.tone} data-testid="sg-check-row" data-state={x.state}><b dir="auto">📄 {x.name}</b><span>{tr(v.key, v.vars)}</span>{x.record && <span className="small mute" dir="auto">{tr("sg.check_of", { name: x.record.name })}</span>}</li>;
      })}</ul>}
    </div>
  );
}

/** E4: the page grid (move, turn, delete) and the tools beside it; every result is a new, checked file. */
function Organise({ lang, tab, setDone }: { lang: Lang; tab: Tab; setDone: (d: Done | null) => void }) {
  const tr = (k: string, v?: Record<string, string | number>) => t(lang, k as Key, v);
  const n = tab.doc!.pages.length;
  const [thumbs, setThumbs] = useState<string[]>([]);
  const [order, setOrder] = useState<number[]>(() => Array.from({ length: n }, (_, i) => i));
  const [turns, setTurns] = useState<Record<number, number>>({});
  const [sel, setSel] = useState<number | null>(null);
  const [busy, setBusy] = useState("");
  const [pw, setPw] = useState("");
  const [parts, setParts] = useState("");
  const [dragFrom, setDragFrom] = useState<number | null>(null);
  useEffect(() => { pdfCall<{ ok: boolean; thumbs: string[] }>("thumbs", [tab.file.id], { max: 300 }).then((r) => setThumbs(r.thumbs ?? [])).catch(() => {}); }, [tab.file.id]);
  const changed = order.length !== n || order.some((p, i) => p !== i) || Object.values(turns).some((x) => x % 360);
  async function run(op: string, ids: string[], args: Record<string, unknown> = {}) {
    setBusy(op);
    const r = await pdfCall<Answer & { made?: { id?: string; name: string }[] }>(op, ids, args).catch((e) => ({ ok: false, refused: String(e) }) as Answer);
    setBusy("");
    if (!r.ok) { const k = `pdf.err.${r.refused}`; const s = tr(k); setDone({ text: s !== k ? s : tr("pdf.err.other", { why: String(r.refused) + (r.detail ? `: ${r.detail}` : "") }), bad: true }); return; }
    const made = (r.made as { id?: string; name: string }[] | undefined) ?? [{ id: r.id as string, name: String(r.name ?? baseName(String(r.path))) }];
    setDone({ text: tr(made.length > 1 ? "pdf.made_many" : "pdf.made", { name: made[0].name, n: made.length }), id: made[0].id });
  }
  return (
    <div className="col" data-testid="pdf-organise">
      <div className="pdfgrid">
        {order.map((p, i) => (
          <button key={p} className={"thumb" + (sel === i ? " on" : "")} draggable onDragStart={() => setDragFrom(i)} onDragOver={(e) => e.preventDefault()}
            onDrop={() => { if (dragFrom !== null) setOrder(movePage(order, dragFrom, i)); setDragFrom(null); }} onClick={() => setSel(sel === i ? null : i)} data-testid="pdf-thumb">
            {thumbs[p] ? <img src={thumbs[p]} alt="" style={{ transform: `rotate(${turns[p] ?? 0}deg)` }} /> : <span className="ph" />}
            <span className="small">{i + 1}{p !== i ? ` (${tr("pdf.was", { n: p + 1 })})` : ""}</span>
          </button>
        ))}
      </div>
      {sel !== null && (
        <div className="row wrap">
          <button className="ghost mini" disabled={sel === 0} onClick={() => { setOrder(movePage(order, sel, sel - 1)); setSel(sel - 1); }}>{tr("pdf.move_up")}</button>
          <button className="ghost mini" disabled={sel === order.length - 1} onClick={() => { setOrder(movePage(order, sel, sel + 1)); setSel(sel + 1); }}>{tr("pdf.move_down")}</button>
          <button className="ghost mini" onClick={() => setTurns({ ...turns, [order[sel]]: (turns[order[sel]] ?? 0) + 90 })}>{tr("pdf.turn_page")}</button>
          <button className="ghost mini coralbtn" disabled={order.length < 2} onClick={() => { setOrder(order.filter((_, i) => i !== sel)); setSel(null); }}>{tr("pdf.delete_page")}</button>
        </div>
      )}
      <div className="row wrap">
        <button className="gold mini" disabled={!changed || !!busy} onClick={() => run("pages", [tab.file.id], { keep: order.map((p) => p + 1), turn: turnsByPage(turns) })} data-testid="pdf-pages-save">{tr("pdf.save_new")}</button>
        <button className="ghost mini" disabled={!changed} onClick={() => { setOrder(Array.from({ length: n }, (_, i) => i)); setTurns({}); }}>{tr("pdf.undo")}</button>
      </div>
      <p className="small mute">{tr("pdf.original_kept")}</p>
      <h3>{tr("pdf.tools_more")}</h3>
      <div className="tools">
        <button className="ghost mini" disabled={!!busy} onClick={async () => { const more = await pdfPick(true); if (more.length) run("merge", [tab.file.id, ...more.map((m) => m.id)]); }}>{tr("pdf.merge")}</button>
        <span className="row"><input className="field" style={{ width: 90 }} value={parts} onChange={(e) => setParts(e.target.value)} placeholder="1-3, 4-6" aria-label={tr("pdf.split_hint")} />
          <button className="ghost mini" disabled={!!busy} onClick={() => { const ps = parseParts(parts, n); if (parts.trim() && !ps) { setDone({ text: tr("pdf.err.parts"), bad: true }); return; } run("split", [tab.file.id], ps ? { parts: ps } : {}); }}>{tr("pdf.split")}</button></span>
        <button className="ghost mini" disabled={!!busy} onClick={() => run("compress", [tab.file.id])}>{busy === "compress" ? tr("pdf.working") : tr("pdf.compress")}</button>
        <button className="ghost mini" disabled={!!busy} onClick={async () => { const pics = await pdfPick(true, true); if (pics.length) run("images", pics.map((x) => x.id)); }}>{tr("pdf.pictures")}</button>
        <button className="ghost mini" disabled={!!busy} onClick={() => run("numbers", [tab.file.id], { pattern: "{n} / {total}" })}>{tr("pdf.numbers")}</button>
        <span className="row"><input className="field" type="password" style={{ width: 120 }} value={pw} onChange={(e) => setPw(e.target.value)} placeholder={tr("pdf.password_hint")} aria-label={tr("pdf.password_hint")} />
          <button className="ghost mini" disabled={!!busy || pw.length < 4} onClick={() => { run("password", [tab.file.id], { password: pw }); setPw(""); }}>{tr("pdf.password")}</button></span>
      </div>
    </div>
  );
}

/** C3 + C4: PDF → Word (layout first, checked page by page) and tables → Excel (formulas checked). */
function Convert({ lang, tab, setDone }: { lang: Lang; tab: Tab; setDone: (d: Done | null) => void }) {
  const tr = (k: string, v?: Record<string, string | number>) => t(lang, k as Key, v);
  const [busy, setBusy] = useState("");
  const [word, setWord] = useState<Answer | null>(null);
  const [xl, setXl] = useState<Answer | null>(null);
  async function go(op: "to_word" | "to_excel") {
    setBusy(op);
    const r = await pdfCall<Answer>(op, [tab.file.id]).catch((e) => ({ ok: false, refused: String(e) }) as Answer);
    setBusy("");
    if (op === "to_word") setWord(r); else setXl(r);
    if (!r.ok) { const k = `pdf.err.${r.refused}`; const s = tr(k); setDone({ text: s !== k ? s : tr("pdf.err.other", { why: String(r.refused) }), bad: true }); }
    else setDone({ text: tr("pdf.made", { name: baseName(String(r.path)) }), id: r.id as string });
  }
  const pages = (word?.pages as { page: number; lines: number; found: number; ok: boolean; max_dy: number; max_width: number }[] | undefined) ?? [];
  const score = useMemo(() => pages.length ? Math.round(1000 * pages.reduce((s, p) => s + p.found / Math.max(1, p.lines), 0) / pages.length) / 10 : 0, [word]);
  const check = xl?.check as { ok: boolean; cells: number; wrong: unknown[] } | undefined;
  return (
    <div className="col" data-testid="pdf-convert">
      <p className="small mute">{tr("pdf.word_line")}</p>
      <button className="gold" disabled={!!busy} onClick={() => go("to_word")} data-testid="pdf-to-word">{busy === "to_word" ? tr("pdf.word_busy") : tr("pdf.to_word")}</button>
      {word && !word.ok && word.refused === "office_missing" && <PdfOfficeOffer lang={lang} line={tr("pdf.err.office_missing")} />}
      {word?.ok && (
        <div className="score" data-testid="pdf-word-score">
          <p><b>{word.same ? "✓ " : "⚠ "}{tr(word.same ? "pdf.word_same" : "pdf.word_diff", { s: score, r: Number(word.rounds) })}</b></p>
          <ul className="small">{pages.map((p) => <li key={p.page}>{tr(p.ok ? "pdf.word_page_ok" : "pdf.word_page_bad", { p: p.page, f: p.found, l: p.lines, w: p.max_width })}</li>)}</ul>
          {Number(word.pages_src) !== Number(word.pages_out) && <p className="small warn">{tr("pdf.word_breaks", { a: Number(word.pages_src), b: Number(word.pages_out) })}</p>}
        </div>
      )}
      <hr />
      <p className="small mute">{tr("pdf.excel_line")}</p>
      <button className="gold" disabled={!!busy} onClick={() => go("to_excel")} data-testid="pdf-to-excel">{busy === "to_excel" ? tr("pdf.working") : tr("pdf.to_excel")}</button>
      {xl?.ok && (
        <p className="small" data-testid="pdf-excel-check">{tr(Number(xl.tables) === 1 ? "pdf.excel_done_one" : "pdf.excel_done", { t: Number(xl.tables), f: Number(xl.formulas) })}{" "}
          {check ? (check.ok ? tr("pdf.excel_checked", { c: check.cells }) : tr("pdf.excel_wrong", { n: check.wrong.length })) : tr("pdf.excel_unchecked")}</p>
      )}
    </div>
  );
}

/** U7: wait this long after the last stroke before reading (more strokes of the same writing may come). */
const JOIN_WAIT = 2600;
/** The ink as a PNG (base64, no prefix) for the Photos model: black on white, about 96 px high writing. */
async function inkPng(m: Mark): Promise<string> {
  const { svg, w, h } = inkSvg(m);
  const img = new Image();
  img.src = "data:image/svg+xml;utf8," + encodeURIComponent(svg);
  await img.decode();
  const c = document.createElement("canvas");
  c.width = w; c.height = h;
  c.getContext("2d")!.drawImage(img, 0, 0);
  return c.toDataURL("image/png").split(",")[1];
}
