// HS2 + HS5: the small tag under an ink and the ink's own menu. What they show is decided in inkState.ts;
// these only draw it (tested in tests/inkTag.test.ts).
import type { Lang } from "./i18n";
import { t } from "./i18n";
import type { InkTag as Tag } from "./inkState";
import { DRAW_COLORS, DRAW_COLOR_NAMES } from "./ink";

const stop = (e: { stopPropagation: () => void }) => e.stopPropagation(); // a press on the tag never starts a stroke

/** HS-U1..U3: "Reading…", "Couldn't read · Type it · Try again", "Waiting for the Photos model · Turn it on". */
export function InkTag({ lang, tag, style, onType, onAgain, onModels }: {
  lang: Lang; tag: Tag; style?: React.CSSProperties; onType: () => void; onAgain: () => void; onModels: () => void;
}) {
  if (!tag) return null;
  const cls = "inktag" + (tag === "cant_read" ? " bad" : "");
  return (
    <div className={cls} style={style} role="status" data-testid="pdf-inktag" data-tag={tag} onPointerDown={stop} onContextMenu={stop}>
      {tag === "reading" && <span>{t(lang, "pdf.ink.reading")}</span>}
      {tag === "cant_read" && <>
        <span>{t(lang, "pdf.ink.cant")}</span><span aria-hidden="true">·</span>
        <button type="button" onClick={onType} data-testid="pdf-ink-type">{t(lang, "pdf.ink.type")}</button><span aria-hidden="true">·</span>
        <button type="button" onClick={onAgain} data-testid="pdf-ink-again">{t(lang, "pdf.ink.again")}</button>
      </>}
      {tag === "model_off" && <>
        <span>{t(lang, "pdf.ink.waiting")}</span><span aria-hidden="true">·</span>
        <button type="button" onClick={onModels} data-testid="pdf-ink-models">{t(lang, "pdf.ink.turn_on")}</button>
      </>}
    </div>
  );
}

/** HS5: right-click (long-press on the phone) on any ink: Change colour (the Draw tool's colours) · Turn into text
 *  (off while it is read or has its card) · Erase. */
export function InkMenu({ lang, canTurn, color, style, onColour, onTurn, onErase, onClose }: {
  lang: Lang; canTurn: boolean; color: string; style?: React.CSSProperties; onColour: (c: string) => void; onTurn: () => void; onErase: () => void; onClose: () => void;
}) {
  return (
    <div className="inkmenu" role="menu" aria-label={t(lang, "pdf.ink.menu")} style={style} data-testid="pdf-inkmenu"
      onPointerDown={stop} onContextMenu={(e) => { e.preventDefault(); e.stopPropagation(); }} onKeyDown={(e) => { if (e.key === "Escape") onClose(); }}>
      <div className="inkcol" role="group" aria-label={t(lang, "pdf.ink.colour")} data-testid="pdf-ink-colour">
        <span>{t(lang, "pdf.ink.colour")}</span>
        <span className="inksw">{DRAW_COLORS.map((c, i) => (
          <button key={c} type="button" role="menuitemradio" aria-checked={c === color} className={"sw" + (c === color ? " on" : "")} style={{ background: c }}
            aria-label={t(lang, `pdf.col.${DRAW_COLOR_NAMES[i]}`)} title={t(lang, `pdf.col.${DRAW_COLOR_NAMES[i]}`)} onClick={() => onColour(c)} data-testid={"pdf-ink-col-" + DRAW_COLOR_NAMES[i]} />
        ))}</span>
      </div>
      <button type="button" role="menuitem" className="on" disabled={!canTurn} onClick={onTurn} data-testid="pdf-ink-turn" autoFocus>
        <b aria-hidden="true">Aa</b> {t(lang, "pdf.ink.to_text")}
      </button>
      <button type="button" role="menuitem" onClick={onErase} data-testid="pdf-ink-erase">{t(lang, "pdf.erase")}</button>
    </div>
  );
}
