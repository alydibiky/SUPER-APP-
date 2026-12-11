// LC6 (Ali's NO1): the files of a folder as rows like Notion: Project, Crane, Type, Date, Tags. "Fill with AI" fills
// what is empty (never over Ali's own values); click a cell to change it. Views: Table, Board by project, Gallery.
import { useEffect, useMemo, useState } from "react";
import { t, type Lang } from "./i18n";
import { filesFill, filesRows, filesSet, type Props, type Row } from "./fileRows";
import { mb } from "./organize";

const ICON: Record<string, string> = { PDF: "📄", Document: "📝", Spreadsheet: "📊", Image: "🖼", Drawing: "📐", Audio: "🎧", Video: "🎬", Other: "📁" };

export function FilesLibrary({ lang, folder }: { lang: Lang; folder: string }) {
  const [rows, setRows] = useState<Row[]>([]);
  const [view, setView] = useState<"table" | "board" | "gallery">("table");
  const [q, setQ] = useState("");
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState("");
  const load = () => filesRows(folder).then(setRows).catch((e) => setMsg(String(e)));
  useEffect(() => { if (folder) void load(); }, [folder]); // eslint-disable-line react-hooks/exhaustive-deps
  const shown = useMemo(() => { const k = q.trim().toLowerCase(); return k ? rows.filter((r) => [r.name, r.props.project, r.props.crane, r.kind, ...r.props.tags].join(" ").toLowerCase().includes(k)) : rows; }, [rows, q]);
  const save = async (r: Row, p: Props) => { await filesSet(folder, [[r.path, { ...p, by: "ali" }]]); await load(); };
  const fill = async () => {
    setBusy(true); setMsg("");
    try {
      const got = await filesFill(rows.map((r) => r.name));
      // only what is empty is filled; Ali's own values stay
      const items: [string, Props][] = rows.filter((r) => got[r.name] && r.props.by !== "ali").map((r) => [r.path, { ...got[r.name], by: "ai" }]);
      const n = await filesSet(folder, items);
      setMsg(t(lang, "fl.filled", { n }));
      await load();
    } catch (e) { setMsg(String(e)); } finally { setBusy(false); }
  };
  const cell = (r: Row, k: "project" | "crane") => (
    <input className="fl-cell" value={r.props[k]} dir="auto" onChange={(e) => setRows(rows.map((x) => (x.path === r.path ? { ...x, props: { ...x.props, [k]: e.target.value } } : x)))} onBlur={() => void save(r, r.props)} aria-label={t(lang, `fl.${k}` as const)} data-testid={`fl-${k}`} />
  );
  const date = (ms: number) => new Date(ms).toISOString().slice(0, 10);
  const projects = [...new Set(shown.map((r) => r.props.project || t(lang, "fl.noProject")))];
  return (
    <div data-testid="fl">
      <div className="row wrap">
        <div className="st-seg" role="radiogroup">{(["table", "board", "gallery"] as const).map((v) => <button key={v} role="radio" aria-checked={view === v} className={view === v ? "on" : ""} onClick={() => setView(v)} data-testid={"fl-view-" + v}>{t(lang, `fl.v.${v}` as const)}</button>)}</div>
        <input className="grow" value={q} onChange={(e) => setQ(e.target.value)} placeholder={t(lang, "fl.search")} dir="auto" data-testid="fl-search" />
        <button className="gold" disabled={busy || !rows.length} onClick={() => void fill()} data-testid="fl-fill">{t(lang, busy ? "fl.filling" : "fl.fill")}</button>
      </div>
      <p className="small mute">{t(lang, "fl.sub", { n: rows.length })}</p>
      {msg && <p className="small cn-note" role="status" data-testid="fl-msg">{msg}</p>}
      {view === "table" && (
        <div className="tw"><table className="st-tbl fl-tbl" data-testid="fl-table">
          <thead><tr><th>{t(lang, "fl.name")}</th><th>{t(lang, "fl.project")}</th><th>{t(lang, "fl.crane")}</th><th>{t(lang, "fl.type")}</th><th>{t(lang, "fl.date")}</th><th>{t(lang, "fl.tags")}</th></tr></thead>
          <tbody>{shown.map((r) => <tr key={r.path} data-testid="fl-row"><td dir="auto">{ICON[r.kind] ?? "📁"} {r.name}<div className="small mute">{mb(r.size)}</div></td><td>{cell(r, "project")}</td><td>{cell(r, "crane")}</td><td>{r.kind}</td><td className="num">{date(r.modified_ms)}</td>
            <td><input className="fl-cell" value={r.props.tags.join(", ")} dir="auto" onChange={(e) => setRows(rows.map((x) => (x.path === r.path ? { ...x, props: { ...x.props, tags: e.target.value.split(",").map((s) => s.trim()) } } : x)))} onBlur={() => void save(r, { ...r.props, tags: r.props.tags.filter(Boolean) })} aria-label={t(lang, "fl.tags")} data-testid="fl-tags" /></td></tr>)}</tbody>
        </table></div>
      )}
      {view === "board" && (
        <div className="fl-board" data-testid="fl-board">{projects.map((p) => (
          <div key={p} className="fl-col"><b>{p}</b> <span className="small mute">{shown.filter((r) => (r.props.project || t(lang, "fl.noProject")) === p).length}</span>
            {shown.filter((r) => (r.props.project || t(lang, "fl.noProject")) === p).map((r) => <div key={r.path} className="card fl-card small" dir="auto">{ICON[r.kind] ?? "📁"} {r.name}{r.props.crane && <div className="mute">🏗 {r.props.crane}</div>}{r.props.tags.length > 0 && <div className="mute">{r.props.tags.map((x) => "#" + x).join(" ")}</div>}</div>)}
          </div>))}
        </div>
      )}
      {view === "gallery" && (
        <div className="fl-gallery" data-testid="fl-gallery">{shown.map((r) => <div key={r.path} className="card fl-tile" dir="auto"><div className="fl-big">{ICON[r.kind] ?? "📁"}</div><b className="small">{r.name}</b><div className="small mute">{r.props.project || "—"} · {date(r.modified_ms)}</div></div>)}</div>
      )}
    </div>
  );
}
