// Screen helper window (Ali's OK SC1 + SC2): the picture of the screen, full screen. Draw a box around anything and
// ask (SC1); or "Where do I click to …" → an arrow on the picture, then "Next step" takes a new picture (SC2). It
// only shows; it never clicks. Esc or ✕ closes it and the picture is dropped.
import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { inTauri } from "./engine";
import { t, type Lang } from "./i18n";
import { screenAgain, screenAsk, screenClose, screenFind, screenPicture, toScreen, type Rect } from "./screen";

export function ScreenHelper() {
  const lang: Lang = (() => { try { return (localStorage.getItem("sa_lang") as Lang) || "en"; } catch { return "en"; } })();
  const [pic, setPic] = useState<{ w: number; h: number; png: string } | null>(null);
  const [box, setBox] = useState<Rect | null>(null);
  const [drag, setDrag] = useState<{ x: number; y: number } | null>(null);
  const [q, setQ] = useState("");
  const [ans, setAns] = useState("");
  const [busy, setBusy] = useState(false);
  const [mode, setMode] = useState<"ask" | "where">("ask");
  const [arrow, setArrow] = useState<Rect | null>(null);
  const img = useRef<HTMLImageElement>(null);
  const load = async () => { setBox(null); setAns(""); setArrow(null); try { setPic(await screenPicture()); } catch { setPic(null); } };
  useEffect(() => {
    void load();
    if (!inTauri()) return;
    let off: (() => void) | undefined;
    listen("screen-shot", () => void load()).then((u) => { off = u; });
    const esc = (e: KeyboardEvent) => { if (e.key === "Escape") void screenClose(); };
    window.addEventListener("keydown", esc);
    return () => { off?.(); window.removeEventListener("keydown", esc); };
  }, []);
  const at = (e: React.PointerEvent) => { const r = img.current!.getBoundingClientRect(); return { x: e.clientX - r.left, y: e.clientY - r.top }; };
  const shownW = () => img.current?.getBoundingClientRect().width ?? 1;
  const go = async () => {
    if (!pic || !q.trim()) return;
    setBusy(true); setAns(""); setArrow(null);
    try {
      if (mode === "ask") setAns(await screenAsk(box ? toScreen(box, shownW(), pic.w) : { x: 0, y: 0, w: pic.w, h: pic.h }, q));
      else { const r = await screenFind(q); if (r) { const k = shownW() / pic.w; setArrow({ x: r.x * k, y: r.y * k, w: r.w * k, h: r.h * k }); setAns(t(lang, "scr.clickThere")); requestAnimationFrame(() => document.querySelector('[data-testid="sc-target"]')?.scrollIntoView({ block: "center" })); } else setAns(t(lang, "scr.notFound")); }
    } catch (e) { setAns(String(e) === "no_model" ? t(lang, "fo.noPhotosModel") : String(e)); } finally { setBusy(false); }
  };
  return (
    <div className="sc" data-testid="screen-helper">
      {pic && (
        <div className="sc-pic" onPointerDown={(e) => { if (mode !== "ask") return; const p = at(e); setDrag(p); setBox({ ...p, w: 0, h: 0 }); }}
          onPointerMove={(e) => { if (!drag) return; const p = at(e); setBox({ x: Math.min(p.x, drag.x), y: Math.min(p.y, drag.y), w: Math.abs(p.x - drag.x), h: Math.abs(p.y - drag.y) }); }}
          onPointerUp={() => setDrag(null)} data-testid="sc-pic">
          <img ref={img} src={`data:image/png;base64,${pic.png}`} alt={t(lang, "scr.picture")} draggable={false} />
          {box && box.w > 3 && <div className="sc-box" style={{ left: box.x, top: box.y, width: box.w, height: box.h }} />}
          {arrow && <><div className="sc-target" style={{ left: arrow.x, top: arrow.y, width: arrow.w, height: arrow.h }} data-testid="sc-target" />
            <div className="sc-arrow" style={{ left: arrow.x + arrow.w / 2 - 20, top: arrow.y + arrow.h + 6 }}>⬆</div></>}
        </div>
      )}
      <div className="sc-bar card">
        <div className="st-seg" role="radiogroup">{(["ask", "where"] as const).map((m) => <button key={m} role="radio" aria-checked={mode === m} className={mode === m ? "on" : ""} onClick={() => { setMode(m); setAns(""); setArrow(null); setBox(null); }} data-testid={"sc-mode-" + m}>{t(lang, `scr.mode.${m}` as const)}</button>)}</div>
        <input value={q} onChange={(e) => setQ(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") void go(); }} placeholder={t(lang, mode === "ask" ? "scr.askHint" : "scr.whereHint")} dir="auto" data-testid="sc-q" autoFocus />
        <button className="gold" disabled={busy || !q.trim()} onClick={() => void go()} data-testid="sc-go">{t(lang, busy ? "scr.looking" : "scr.go")}</button>
        {mode === "where" && <button className="ghost" onClick={async () => { await screenAgain(); await load(); }} data-testid="sc-next">{t(lang, "scr.next")}</button>}
        <button className="ghost" onClick={() => void screenClose()} aria-label={t(lang, "scr.close")} data-testid="sc-close">✕</button>
        {ans && <p className="sc-ans" dir="auto" role="status" data-testid="sc-ans">{ans}</p>}
        <p className="small mute">{t(lang, mode === "ask" ? "scr.askHelp" : "scr.whereHelp")}</p>
      </div>
    </div>
  );
}

/** The sidebar page: what it does, the keys, and Try it. */
export function ScreenHelperPage({ lang }: { lang: Lang }) {
  return (
    <div className="card sc-page" data-testid="screen-page">
      <h1>{t(lang, "scr.title")}</h1>
      <p>{t(lang, "scr.what")}</p>
      <p><kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>Space</kbd></p>
      <button className="gold" onClick={() => void import("./screen").then((m) => m.screenStart())} data-testid="sc-try">{t(lang, "scr.try")}</button>
      <p className="small mute">{t(lang, "scr.privacy")}</p>
    </div>
  );
}
