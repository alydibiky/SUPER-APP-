// MC1 (Ali's OK 2026-12-11): Settings → Outside tools. Add Notion, GitHub or another MCP tool; before it can do
// anything, Ali sees every action it offers sorted "Reads (free)" / "Asks you first" / "Never" and gives his OK once:
// "Reading only" or "Reading + changes (each change asks)". Keys go to Windows Credential Manager, never shown again.
import { useEffect, useState } from "react";
import { t, type Lang } from "./i18n";
import { looksLikeKey, mcpAdd, mcpMode, mcpRefresh, mcpRemove, mcpStop, mcpView, splitArgs, type McpTool, type McpView, type Mode, type Preset } from "./mcp";

function Actions({ lang, tool }: { lang: Lang; tool: McpTool }) {
  const groups: ["free" | "asks" | "never", string][] = [["free", "mcp.free"], ["asks", "mcp.asks"], ["never", "mcp.never"]];
  return (
    <div className="mcp-acts" data-testid="mcp-actions">
      {groups.map(([g, k]) => {
        const list = tool.tools.filter((a) => a.may === g);
        if (!list.length) return null;
        return (
          <div key={g} className={"mcp-group mcp-" + g} data-testid={"mcp-" + g}>
            <b>{t(lang, k as never, { n: list.length })}</b>
            <ul>{list.map((a) => <li key={a.name}><code>{a.name}</code> <span className="mute small">{a.description}</span></li>)}</ul>
          </div>
        );
      })}
    </div>
  );
}

export function McpSection({ lang }: { lang: Lang }) {
  const [v, setV] = useState<McpView | null>(null);
  const [pick, setPick] = useState<Preset | null>(null);
  const [name, setName] = useState("");
  const [line, setLine] = useState("");
  const [key, setKey] = useState("");
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState("");
  const [sure, setSure] = useState<string | null>(null);
  const load = () => mcpView().then(setV).catch(() => {});
  useEffect(() => { void load(); }, []);
  if (!v) return null;
  const choose = (p: Preset) => { setPick(p); setName(p.id === "custom" ? "" : p.name); setLine(p.how === "http" ? p.url ?? "" : [p.command, ...(p.args ?? [])].join(" ")); setKey(""); setErr(""); };
  const add = async () => {
    if (!pick) return;
    setErr("");
    if (looksLikeKey(line)) { setErr(t(lang, "mcp.keyInLine")); return; }
    const http = /^https?:\/\//i.test(line.trim());
    const parts = splitArgs(line);
    setBusy(true);
    try {
      await mcpAdd({ name: name.trim(), how: http ? "http" : "stdio", command: http ? "" : parts[0] ?? "", args: http ? [] : parts.slice(1), url: http ? line.trim() : "", key_env: pick.key_env ?? "" }, key.trim() || null);
      setPick(null); setKey("");
      await load();
    } catch (e) { setErr(t(lang, "mcp.addFailed", { e: String(e).replace(/^Error: /, "") })); }
    finally { setBusy(false); }
  };
  const mode = async (id: string, m: Mode) => { await mcpMode(id, m); await load(); };
  return (
    <section className="card" aria-labelledby="set-mcp" data-testid="set-mcp">
      <h2 id="set-mcp">{t(lang, "mcp.title")}</h2>
      <p className="mute small">{t(lang, "mcp.sub")}</p>
      {v.tools.map((tool) => (
        <div key={tool.id} className="mcp-tool" data-testid={"mcp-tool-" + tool.id}>
          <div className="row wrap">
            <b className="grow">{tool.name}</b>
            <span className={"tag " + (tool.mode === "off" ? "mno" : "mok")} data-testid="mcp-state">{t(lang, tool.mode === "off" ? (tool.ok ? "mcp.off" : "mcp.notYet") : tool.mode === "read_only" ? "mcp.readOnly" : "mcp.changes")}</span>
          </div>
          <div className="mute small" dir="ltr">{tool.where}{tool.has_key ? " · 🔑 " + t(lang, "mcp.keyKept") : ""}</div>
          {!tool.ok && <p className="small" data-testid="mcp-okline"><b>{t(lang, "mcp.okFirst")}</b></p>}
          <Actions lang={lang} tool={tool} />
          <div className="row wrap">
            <button className={tool.mode === "read_only" ? "gold" : "ghost"} onClick={() => void mode(tool.id, "read_only")} data-testid="mcp-ok-read">{t(lang, "mcp.okRead")}</button>
            <button className={tool.mode === "ask_for_changes" ? "gold" : "ghost"} onClick={() => void mode(tool.id, "ask_for_changes")} data-testid="mcp-ok-changes">{t(lang, "mcp.okChanges")}</button>
            {tool.mode !== "off" && <button className="ghost" onClick={() => void mode(tool.id, "off")} data-testid="mcp-off">{t(lang, "mcp.turnOff")}</button>}
            <button className="ghost" onClick={() => void mcpRefresh(tool.id).then(load).catch((e) => setErr(String(e)))} data-testid="mcp-refresh">{t(lang, "mcp.again")}</button>
            {sure === tool.id
              ? <><span className="small">{t(lang, "mcp.sure", { name: tool.name })}</span><button className="ghost coralbtn" onClick={() => void mcpRemove(tool.id).then(() => { setSure(null); return load(); })} data-testid="mcp-remove-yes">{t(lang, "mcp.removeYes")}</button><button className="ghost" onClick={() => setSure(null)}>{t(lang, "ln.cancel")}</button></>
              : <button className="ghost" onClick={() => setSure(tool.id)} data-testid="mcp-remove">{t(lang, "mcp.remove")}</button>}
          </div>
        </div>
      ))}
      {!pick ? (
        <div className="row wrap" data-testid="mcp-presets">
          {v.presets.map((p) => <button key={p.id} className="ghost" onClick={() => choose(p)} data-testid={"mcp-add-" + p.id}>＋ {p.name}</button>)}
        </div>
      ) : (
        <div className="mcp-form" data-testid="mcp-form">
          <label>{t(lang, "mcp.name")}<input value={name} onChange={(e) => setName(e.target.value)} data-testid="mcp-name" /></label>
          <label>{t(lang, pick.how === "http" ? "mcp.url" : "mcp.command")}<input dir="ltr" value={line} onChange={(e) => setLine(e.target.value)} data-testid="mcp-line" /></label>
          {pick.needs === "node" && !v.node && <p className="mwarn small" data-testid="mcp-node">{t(lang, "mcp.needsNode")}</p>}
          {(pick.key_env || pick.how === "http" || pick.id === "custom") && (
            <label>{t(lang, "mcp.key")}<input type="password" autoComplete="off" value={key} onChange={(e) => setKey(e.target.value)} data-testid="mcp-key" /></label>
          )}
          {pick.key_help && <p className="mute small" data-testid="mcp-keyhelp">{pick.key_help}</p>}
          <p className="mute small">🔒 {t(lang, "mcp.keySafe")}</p>
          <div className="row wrap">
            <button className="gold" disabled={busy || !name.trim() || !line.trim()} onClick={() => void add()} data-testid="mcp-add">{t(lang, busy ? "mcp.adding" : "mcp.add")}</button>
            <button className="ghost" onClick={() => setPick(null)}>{t(lang, "ln.cancel")}</button>
          </div>
        </div>
      )}
      {err && <p className="mwarn small" role="alert" data-testid="mcp-err">{err}</p>}
      {v.tools.length > 0 && (
        <label className="row small"><input type="checkbox" checked={v.stopped} onChange={(e) => void mcpStop(e.target.checked).then(load)} data-testid="mcp-stop" /> {t(lang, "mcp.stop")}</label>
      )}
    </section>
  );
}
