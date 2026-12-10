// Settings → Connections (Ali's OK U1–U9: CN1 cards + CN2 table switch, CN4 reading only first, U4 today's line,
// U7 Disconnect). Rust decides every rule (src-tauri/src/connections.rs); this screen only shows and asks.
import { useEffect, useState } from "react";
import { cells, connDisconnect, connSending, connView, excelChoose, excelView, type Cell, type ConnRow, type ConnView, type ExcelView } from "./connections";
import { t, type Key, type Lang } from "./i18n";
import { errText, GmailGuide } from "./GmailGuide";
import { gmailConnect } from "./gmail";

const localDay = () => { const d = new Date(); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`; };
const LOGO: Record<string, [string, string]> = { onedrive: ["X", "#0f7b3e"], gmail: ["G", "#c5221f"], outlook: ["O", "#0a64c2"], drive: ["D", "#1a73e8"], whatsapp: ["W", "#128c4a"] };
const Logo = ({ id }: { id: string }) => <span className="cn-logo" style={{ background: LOGO[id]?.[1] }} aria-hidden="true">{LOGO[id]?.[0]}</span>;

export function ConnectionsSection({ lang }: { lang: Lang }) {
  const [v, setV] = useState<ConnView | null>(null);
  const [table, setTable] = useState(false);
  const [note, setNote] = useState<Record<string, string>>({});
  const [sure, setSure] = useState<string | null>(null);
  const [xl, setXl] = useState<ExcelView | null>(null);
  const [guide, setGuide] = useState(false);
  useEffect(() => { connView(localDay()).then(setV).catch(() => {}); excelView().then(setXl).catch(() => {}); }, []);
  if (!v) return null;
  const say = (id: string, text: string) => setNote((n) => ({ ...n, [id]: text }));
  const refresh = () => connView(localDay()).then(setV).catch(() => {});
  // GG-U5: Gmail sending asks Google again (for send permission) before the switch turns on
  const sending = (r: ConnRow, on: boolean) => (r.app.id === "gmail" && on && v.ready.includes("gmail")
    ? (say(r.app.id, t(lang, "gm.sendAsk")), gmailConnect(true).then(() => refresh()).then(() => say(r.app.id, t(lang, "cn.sendOnDone"))).catch((e) => say(r.app.id, t(lang, "gm.notConnected", { e: errText(lang, e) }))))
    : connSending(r.app.id, on, localDay()).then((nv) => { setV(nv); say(r.app.id, t(lang, on ? "cn.sendOnDone" : "cn.sendOffDone")); }).catch(() => {}));
  const disconnect = (r: ConnRow) => connDisconnect(r.app.id, localDay()).then((nv) => { setV(nv); setSure(null); say(r.app.id, t(lang, "cn.gone", { app: r.app.name, provider: r.app.provider })); }).catch(() => {});
  // WhatsApp can't read (U1): connected means "sending off", not "reading only"
  // X1–X5: Excel and files on OneDrive = the OneDrive folder on this laptop (no sign-in): its own card body
  const folderCard = (r: ConnRow) => (
    <div className={"cn-card " + (xl?.folder ? "reading" : "off")} key={r.app.id} data-testid={"cn-card-" + r.app.id}>
      <div className="cn-top"><span className="cn-name"><Logo id={r.app.id} /> <b>{r.app.name}</b></span><span className={"cn-pill " + (xl?.folder ? "reading" : "off")}>{t(lang, xl?.folder ? "cn.xl.reading" : "cn.xl.none")}</span></div>
      {xl?.folder ? (
        <>
          <p className="small"><b>{t(lang, "cn.xl.folder")}</b> <span className="cn-path" data-testid="cn-xl-folder">{xl.folder}</span></p>
          <p className="small mute">{t(lang, "cn.xl.how", { n: xl.files })}</p>
          {xl.newest.length > 0 && <ul className="cn-files small">{xl.newest.map((f) => <li key={f.file}>📗 {f.file}</li>)}</ul>}
        </>
      ) : <p className="small">{t(lang, "cn.xl.noneHint")}</p>}
      <div className="row wrap">
        <button className="ghost" onClick={() => excelChoose(false).then(setXl).catch(() => {})} data-testid="cn-xl-choose">{t(lang, xl?.folder ? "cn.xl.other" : "cn.xl.choose")}</button>
        {xl?.chosen && <button className="ghost" onClick={() => excelChoose(true).then(setXl).catch(() => {})} data-testid="cn-xl-reset">{t(lang, "cn.xl.back")}</button>}
      </div>
      <p className="small mute cn-priv">🔒 {t(lang, "cn.xl.priv")}</p>
    </div>
  );
  const stateText = (r: ConnRow) => t(lang, r.state === "off" ? "cn.off" : r.state === "sending" ? "cn.sending" : r.app.reads ? "cn.reading" : "cn.sendingOffOnly");
  const today = (r: ConnRow) => r.state === "off" ? null : (
    <p className="small cn-today" data-testid={"cn-today-" + r.app.id}>{t(lang, "cn.today", { n: r.today.read })} · {r.today.sent.length ? t(lang, "cn.sent", { list: r.today.sent.join(", ") }) : t(lang, "cn.sentNone")}</p>
  );
  const buttons = (r: ConnRow) => r.state === "off" ? (
    <button className="gold" onClick={() => v.ready.includes(r.app.id) && r.app.id === "gmail" ? setGuide(true) : say(r.app.id, t(lang, "cn.notYet", { provider: r.app.provider }))} data-testid={"cn-connect-" + r.app.id}>{t(lang, r.app.reads ? "cn.connect" : "cn.connectSendOff")}</button>
  ) : sure === r.app.id ? (
    <span className="row wrap cn-sure" role="group">
      <span className="small">{t(lang, "cn.sure", { app: r.app.name })}</span>
      <button className="gold" onClick={() => disconnect(r)} data-testid={"cn-yes-" + r.app.id}>{t(lang, "cn.yes")}</button>
      <button className="ghost" onClick={() => setSure(null)}>{t(lang, "sc.cancel")}</button>
    </span>
  ) : (
    <>
      {r.app.send.length > 0 && (r.state === "reading"
        ? <button className="ghost" onClick={() => sending(r, true)} data-testid={"cn-send-" + r.app.id}>{t(lang, "cn.sendOn")}</button>
        : <button className="ghost" onClick={() => sending(r, false)} data-testid={"cn-send-" + r.app.id}>{t(lang, "cn.sendOff")}</button>)}
      <button className="ghost" onClick={() => setSure(r.app.id)} data-testid={"cn-disc-" + r.app.id}>{t(lang, "cn.disconnect")}</button>
    </>
  );
  const cellText = (c: Cell) => c === "—" ? "—" : t(lang, c === "on" ? "cn.cellOn" : c === "off" ? "cn.cellOff" : "cn.cellAsks");
  return (
    <section className="card" aria-labelledby="set-conn" data-testid="set-conn">
      <div className="row wrap cn-head">
        <h2 id="set-conn">🔗 {t(lang, "cn.title")}</h2>
        <span className="cn-switch" role="group" aria-label={t(lang, "cn.view")}>
          <button aria-pressed={!table} onClick={() => setTable(false)} data-testid="cn-cards">{t(lang, "cn.cards")}</button>
          <button aria-pressed={table} onClick={() => setTable(true)} data-testid="cn-table">{t(lang, "cn.table")}</button>
        </span>
      </div>
      <p className="mute small">{t(lang, "cn.hint")}</p>
      {table ? (
        <div className="cn-tw"><table className="cn-tbl" data-testid="cn-tbl">
          <thead><tr><th>{t(lang, "cn.app")}</th><th>{t(lang, "cn.read")}</th><th className="cn-wide">{t(lang, "cn.drafts")}</th><th>{t(lang, "cn.send")}</th><th className="cn-wide">{t(lang, "cn.files")}</th><th className="cn-wide">{t(lang, "cn.asked")}</th></tr></thead>
          <tbody>{v.rows.map((r) => { const c = r.app.id === "onedrive" && xl?.folder ? { read: "on" as Cell, drafts: "—" as Cell, send: "—" as Cell, files: "—" as Cell } : cells(r); return (
            <tr key={r.app.id}><td><Logo id={r.app.id} /> {r.app.name}</td><td>{cellText(c.read)}</td><td className="cn-wide">{cellText(c.drafts)}</td><td>{cellText(c.send)}</td><td className="cn-wide">{cellText(c.files)}</td><td className="small mute cn-wide">{r.scopes.join(" · ") || "—"}</td></tr>
          ); })}</tbody>
        </table></div>
      ) : (
        <div className="cn-cards">{v.rows.map((r) => r.app.id === "onedrive" ? folderCard(r) : (
          <div className={"cn-card " + r.state + (r.app.id === "gmail" && guide && r.state === "off" ? " guiding" : "")} key={r.app.id} data-testid={"cn-card-" + r.app.id}>
            <div className="cn-top"><span className="cn-name"><Logo id={r.app.id} /> <b>{r.app.name}</b></span><span className={"cn-pill " + r.state}>{stateText(r)}</span></div>
            <p className="small"><b>{t(lang, "cn.reads")}</b> {t(lang, ("cn.r." + r.app.id) as Key)}</p>
            <p className="small"><b>{t(lang, "cn.sends")}</b> {t(lang, ("cn.s." + r.app.id) as Key)} <span className="cn-pill asks">{t(lang, "cn.asksFirst")}</span></p>
            {today(r)}
            {r.app.id === "gmail" && guide && r.state === "off" ? <GmailGuide lang={lang} onConnected={() => { setGuide(false); void refresh(); say("gmail", t(lang, "gm.connected")); }} onClose={() => setGuide(false)} /> : <div className="row wrap">{buttons(r)}</div>}
            {note[r.app.id] && <p className="small cn-note" role="status" data-testid={"cn-note-" + r.app.id}>{note[r.app.id]}</p>}
            <p className="small mute cn-priv">🔒 {t(lang, "cn.priv")} · {r.app.helper}{r.app.version ? " " + r.app.version : ""} ({r.app.licence})</p>
          </div>
        ))}</div>
      )}
    </section>
  );
}
