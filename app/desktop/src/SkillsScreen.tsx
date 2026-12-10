// Skills (SK-U5, SK-U6; Ali's picks 2026-12-09: SL3 · SP2 · SA4, "exactly like Claude in everything").
// SL3: the skills in groups (Work · Papers · Learning · Other), each card with its on/off switch.
// SP2: a skill's page with tabs About · Used in · File, plus Edit with the AI, Export for Claude (.zip or a
//      folder) and Remove (asks first; it moves to the skills trash, never deleted for good).
// SA4: one "+ Add skill" menu: From a file… · Drop here · Make one from a chat. Every way ends at the same
//      check card (name, description, size, programs inside → "the app asks you before it ever runs").
// Rust checks every file again when it is saved (skills_store.rs); this screen only shows what it says.
// (The first screen is in archive/skills-screen-v1/.)
import { useEffect, useRef, useState } from "react";
import {
  addSkill, checkSkill, exportSkill, exportSkillFolder, listSkills, onSkillDrop, removeSkill, setSkillGroup, setSkillOn,
  skillsDropHere, skillText, skillUsedIn, type SkillCheck, type SkillRow, type SkillUse, type Upload,
} from "./skills";
import { checkRows, groupSkills, GROUPS, skillError, sourceLine } from "./skillsText";
import { localDigits, t, type Key, type Lang } from "./i18n";

const LTR = (s: string) => "⁨" + s + "⁩";
const ICON: Record<string, string> = { work: "🏗️", papers: "📄", learning: "📚", other: "✦" };

function Switch({ lang, r, onFlip }: { lang: Lang; r: SkillRow; onFlip: () => void }) {
  return (
    <button className={"toggle" + (r.on ? " on" : "")} role="switch" aria-checked={r.on} aria-label={r.name} onClick={onFlip} data-testid={"skill-on-" + r.name}>
      <i aria-hidden="true" /><span className="mute">{t(lang, r.on ? "skills.on" : "skills.off")}</span>
    </button>
  );
}

/** SK-U6: the same check card for every way in (file, folder, drop, made in a chat). */
export function CheckCard({ lang, check, busy, onAdd, onCancel }: { lang: Lang; check: SkillCheck; busy?: boolean; onAdd: (replace: boolean) => void; onCancel: () => void }) {
  const [show, setShow] = useState(false);
  return (
    <div className="confirm skcheck" role="alertdialog" aria-label={t(lang, "skills.check.title", { name: check.name })} data-testid="skill-check">
      <b dir="auto">{t(lang, "skills.check.title", { name: LTR(check.name) })}</b>
      <span className="small" dir="auto">{check.description}</span>
      <dl className="skrows">
        {checkRows(lang, check).map((r) => (
          <div key={r.label} className="skrow"><dt>{r.label}</dt><dd className={r.ask ? "warn" : "ok"} dir="auto">{r.ask ? "⚠ " : "✓ "}{r.value}</dd></div>
        ))}
      </dl>
      {check.exists && <p className="warn small" data-testid="skill-check-exists">{t(lang, "skills.check.exists", { name: LTR(check.name) })}</p>}
      {show && <pre className="skillbody small" dir="ltr" data-testid="skill-check-text">{check.text}</pre>}
      <div className="row wrap">
        <button className="gold" disabled={busy} onClick={() => onAdd(check.exists)} data-testid="skill-check-add">{t(lang, check.exists ? "skills.check.replace" : "skills.check.add")}</button>
        <button className="ghost" onClick={() => setShow(!show)} data-testid="skill-check-show">{t(lang, show ? "skills.check.hide" : "skills.check.show")}</button>
        <button className="ghost" onClick={onCancel} data-testid="skill-check-cancel">{t(lang, "skills.cancel")}</button>
      </div>
    </div>
  );
}

/** SP2: one skill's page. */
function SkillPage({ lang, r, onBack, onFlip, onChanged, onEdit, onOpenChat, say }: {
  lang: Lang; r: SkillRow; onBack: () => void; onFlip: () => void; onChanged: (gone?: boolean) => void;
  onEdit: (name: string) => void; onOpenChat: (id: string) => void; say: (m: { ok?: string; err?: string }) => void;
}) {
  const [tab, setTab] = useState<"about" | "used" | "file">("about");
  const [uses, setUses] = useState<SkillUse[]>([]);
  const [text, setText] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  useEffect(() => { skillUsedIn(r.name).then(setUses).catch(() => setUses([])); }, [r.name]);
  useEffect(() => { if (tab === "file" && text === null) skillText(r.name).then(setText).catch((e) => say({ err: skillError(lang, String(e)) })); }, [tab, r.name]);
  const done = (p: Promise<{ ok: string } | { err: string }>) => p.then((x) => say("ok" in x ? { ok: t(lang, "skills.saved", { path: LTR(x.ok) }) } : { err: skillError(lang, x.err) }));
  const tabs: [typeof tab, string][] = [["about", t(lang, "skills.tab.about")], ["used", t(lang, "skills.tab.used", { n: localDigits(lang, String(uses.length)) })], ["file", t(lang, "skills.tab.file")]];
  return (
    <section className="card skpage" data-testid={"skill-page-" + r.name}>
      <button className="link small skback" onClick={onBack} data-testid="skill-back">{t(lang, "skills.page.back")}</button>
      <div className="row wrap">
        <h2 className="grow skname" dir="ltr"><span aria-hidden="true">{ICON[r.group] ?? ICON.other}</span> {r.name}</h2>
        <Switch lang={lang} r={r} onFlip={onFlip} />
      </div>
      <div className="row wrap sktabs" role="tablist">
        {tabs.map(([id, label]) => <button key={id} role="tab" aria-selected={tab === id} className={tab === id ? "gold" : "ghost"} onClick={() => setTab(id)} data-testid={"skill-tab-" + id}>{label}</button>)}
      </div>
      {tab === "about" && (
        <div className="skabout" role="tabpanel">
          <p dir="auto" className="skdesc">{r.description}</p>
          <dl className="skrows">
            <div className="skrow"><dt>{t(lang, "skills.page.from")}</dt><dd>{sourceLine(lang, r.source)}</dd></div>
            <div className="skrow"><dt>{t(lang, "skills.page.files")}</dt><dd dir="ltr" className="mono">{["SKILL.md", ...r.files].join(" · ")}</dd></div>
            <div className="skrow"><dt>{t(lang, "skills.page.programs")}</dt><dd className={r.programs.length ? "warn" : ""}>{r.programs.length ? t(lang, "skills.page.programsYes", { list: r.programs.map(LTR).join(", ") }) : t(lang, "skills.page.no")}</dd></div>
            <div className="skrow"><dt><label htmlFor="skgroup">{t(lang, "skills.page.group")}</label></dt><dd>
              <select id="skgroup" value={r.group} data-testid="skill-group" onChange={(e) => setSkillGroup(r.name, e.target.value).then(() => onChanged(), (x) => say({ err: skillError(lang, String(x)) }))}>
                {GROUPS.map((g) => <option key={g} value={g}>{t(lang, ("skills.group." + g) as Key)}</option>)}
              </select>
            </dd></div>
          </dl>
          <div className="row wrap">
            <button className="ghost" onClick={() => onEdit(r.name)} data-testid="skill-edit">{t(lang, "skills.page.edit")}</button>
            <button className="ghost" onClick={() => done(exportSkill(r.name))} data-testid="skill-export-zip">{t(lang, "skills.page.exportZip")}</button>
            <button className="ghost" onClick={() => done(exportSkillFolder(r.name))} data-testid="skill-export-folder">{t(lang, "skills.page.exportFolder")}</button>
            {!r.built_in && <button className="ghost" onClick={() => setAsking(true)} data-testid={"skill-remove-" + r.name}>{t(lang, "skills.page.remove")}</button>}
          </div>
          {asking && (
            <div className="confirm small" role="alertdialog" data-testid="skill-remove-ask">
              <span>{t(lang, "skills.removeAsk", { name: LTR(r.name) })}</span>
              <div className="row wrap">
                <button className="gold" onClick={() => removeSkill(r.name).then(() => onChanged(true), (e) => { setAsking(false); say({ err: skillError(lang, String(e)) }); })} data-testid="skill-remove-yes">{t(lang, "skills.remove")}</button>
                <button className="ghost" onClick={() => setAsking(false)}>{t(lang, "skills.cancel")}</button>
              </div>
            </div>
          )}
        </div>
      )}
      {tab === "used" && (
        <div role="tabpanel" data-testid="skill-used">
          {uses.length === 0 ? <p className="mute small">{t(lang, "skills.page.notUsed")}</p> : (
            <ul className="skuses">
              {uses.map((u) => (
                <li key={u.chat + ":" + u.turn}>
                  <span className="grow" dir="auto">{u.question}</span>
                  <span className="mute small" dir="auto">{u.title}</span>
                  <button className="ghost small" onClick={() => onOpenChat(u.chat)}>{t(lang, "skills.page.open")}</button>
                </li>
              ))}
            </ul>
          )}
        </div>
      )}
      {tab === "file" && <pre role="tabpanel" className="skillbody small" dir="ltr" data-testid={"skill-body-" + r.name}>{text ?? ""}</pre>}
    </section>
  );
}

/** A folder dropped in the web view (Tauri sends drops to Rust instead): its files with their paths. */
async function readEntry(e: FileSystemEntry, path: string, out: { path: string; file: File }[]): Promise<void> {
  if (e.isFile) { out.push({ path: path + e.name, file: await new Promise<File>((res, rej) => (e as FileSystemFileEntry).file(res, rej)) }); return; }
  const rd = (e as FileSystemDirectoryEntry).createReader();
  for (;;) {
    const batch = await new Promise<FileSystemEntry[]>((res, rej) => rd.readEntries(res, rej));
    if (!batch.length) break;
    for (const x of batch) await readEntry(x, path + e.name + "/", out);
  }
}

export function SkillsScreen({ lang, onCreate, onEdit, onOpenChat, open }: {
  lang: Lang; onCreate: () => void; onEdit?: (name: string) => void; onOpenChat?: (id: string) => void; open?: { name: string; n: number } | null;
}) {
  const [rows, setRows] = useState<SkillRow[] | null>(null);
  const [page, setPage] = useState<string | null>(open?.name ?? null);
  const [menu, setMenu] = useState(false);
  const [drop, setDrop] = useState(false);
  const [over, setOver] = useState(false);
  const [pending, setPending] = useState<{ up: Upload; check: SkillCheck } | null>(null);
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<{ ok?: string; err?: string } | null>(null);
  const fileRef = useRef<HTMLInputElement>(null);
  const folderRef = useRef<HTMLInputElement>(null);
  const reload = () => listSkills().then(setRows).catch(() => setRows([]));
  useEffect(() => { reload(); }, []);
  useEffect(() => { if (open?.name) setPage(open.name); }, [open?.n]);
  // SK-U6 "Drop here": while this screen is open a drop is a skill to check (Rust reads it), not a chat file
  useEffect(() => {
    skillsDropHere(true).catch(() => {});
    let off = () => {};
    let live = true;
    onSkillDrop((r) => {
      setMenu(false); setDrop(false);
      if ("check" in r) { setMsg(null); setPending({ up: { kind: "dropped" }, check: r.check }); } else { setPending(null); setMsg({ err: skillError(lang, r.err) }); }
    }).then((f) => { if (live) off = f; else f(); });
    return () => { live = false; off(); skillsDropHere(false).catch(() => {}); };
  }, [lang]);

  const check = (up: Upload) => {
    setMsg(null); setMenu(false); setDrop(false);
    checkSkill(up).then((r) => { if ("check" in r) setPending({ up, check: r.check }); else { setPending(null); setMsg({ err: skillError(lang, r.err) }); } });
  };
  const add = (replace: boolean) => {
    if (!pending) return;
    setBusy(true);
    addSkill(pending.up, replace).then((r) => {
      setBusy(false);
      if ("ok" in r) { setPending(null); setMsg({ ok: t(lang, "skills.added", { name: LTR(r.ok) }) }); reload(); }
      else setMsg({ err: skillError(lang, r.err) });
    });
  };
  const flip = (r: SkillRow) => setSkillOn(r.name, !r.on).then(reload).catch((e) => setMsg({ err: skillError(lang, String(e)) }));
  const onDrop = async (ev: React.DragEvent) => {
    ev.preventDefault(); setOver(false);
    const entry = ev.dataTransfer.items?.[0]?.webkitGetAsEntry?.();
    if (entry?.isDirectory) { const out: { path: string; file: File }[] = []; await readEntry(entry, "", out); return check({ kind: "folder", files: out }); }
    const f = ev.dataTransfer.files?.[0];
    if (f) check({ kind: "file", file: f });
  };

  if (!rows) return null;
  const shown = page ? rows.find((r) => r.name === page) : undefined;
  const msgs = (<>
    {msg?.ok && <p className="ok small" data-testid="skills-ok">{msg.ok}</p>}
    {msg?.err && <p className="warn small" data-testid="skills-err">⚠ {msg.err}</p>}
  </>);
  if (shown) return (
    <div className="settings skills" data-testid="skills">
      {msgs}
      <SkillPage key={shown.name} lang={lang} r={shown} onBack={() => setPage(null)} onFlip={() => flip(shown)} say={setMsg}
        onChanged={(gone) => { if (gone) { setPage(null); setMsg({ ok: t(lang, "skills.removed", { name: LTR(shown.name) }) }); } reload(); }}
        onEdit={(n) => onEdit?.(n)} onOpenChat={(id) => onOpenChat?.(id)} />
    </div>
  );
  return (
    <div className={"settings skills" + (over ? " dropping" : "")} data-testid="skills"
      onDragOver={(e) => { if (e.dataTransfer?.types?.includes("Files")) { e.preventDefault(); setOver(true); } }}
      onDragLeave={(e) => { if (e.currentTarget === e.target) setOver(false); }} onDrop={onDrop}>
      <div className="row wrap skhead">
        <h1 className="grow">{t(lang, "skills.count", { n: localDigits(lang, String(rows.length)) })}</h1>
        <div className="skaddwrap">
          <button className="gold" aria-haspopup="menu" aria-expanded={menu} onClick={() => setMenu(!menu)} data-testid="skill-add">{t(lang, "skills.add")} ▾</button>
          {menu && (
            <div className="usingmenu skaddmenu" role="menu" data-testid="skill-add-menu">
              <button role="menuitem" className="feat" onClick={() => { setMenu(false); fileRef.current?.click(); }} data-testid="skill-add-file">{t(lang, "skills.add.file")}</button>
              <button role="menuitem" className="feat" onClick={() => { setMenu(false); setDrop(true); }} data-testid="skill-add-drop">{t(lang, "skills.add.drop")}</button>
              <button role="menuitem" className="feat" onClick={() => { setMenu(false); onCreate(); }} data-testid="skill-create">{t(lang, "skills.add.chat")}</button>
            </div>
          )}
        </div>
        <input ref={fileRef} type="file" accept=".zip,.md,text/markdown,application/zip" hidden data-testid="skill-file"
          onChange={(e) => { const f = e.target.files?.[0]; e.target.value = ""; if (f) check({ kind: "file", file: f }); }} />
        <input ref={folderRef} type="file" hidden data-testid="skill-folder" {...({ webkitdirectory: "", directory: "" } as object)}
          onChange={(e) => { const fs = [...(e.target.files ?? [])]; e.target.value = ""; if (fs.length) check({ kind: "folder", files: fs.map((f) => ({ path: (f as File & { webkitRelativePath?: string }).webkitRelativePath || f.name, file: f })) }); }} />
      </div>
      <p className="mute">{t(lang, "skills.sub")}</p>
      {(drop || over) && (
        <div className="skdrop" data-testid="skill-drop">
          <b>{t(lang, "skills.drop.title")}</b>
          <div className="row wrap">
            <button className="ghost" onClick={() => fileRef.current?.click()}>{t(lang, "skills.drop.file")}</button>
            <button className="ghost" onClick={() => folderRef.current?.click()} data-testid="skill-pick-folder">{t(lang, "skills.drop.folder")}</button>
            <button className="ghost" onClick={() => setDrop(false)}>{t(lang, "skills.cancel")}</button>
          </div>
        </div>
      )}
      {msgs}
      {pending && <CheckCard lang={lang} check={pending.check} busy={busy} onAdd={add} onCancel={() => { setPending(null); setMsg(null); }} />}
      {groupSkills(rows).map((g) => (
        <section key={g.group} className="skgroup" data-testid={"skill-group-" + g.group}>
          <h2 className="sx">{t(lang, ("skills.group." + g.group) as Key)}</h2>
          <ul className="skgrid">
            {g.rows.map((r) => (
              <li key={r.name} className={"skcard" + (r.on ? "" : " off")} data-testid={"skill-" + r.name}>
                <div className="row">
                  <button className="link grow skname" dir="ltr" onClick={() => setPage(r.name)} data-testid={"skill-open-" + r.name}>
                    <span aria-hidden="true">{ICON[r.group] ?? ICON.other}</span> {r.name}
                  </button>
                  <Switch lang={lang} r={r} onFlip={() => flip(r)} />
                </div>
                <span className="small skdesc" dir="auto">{r.description}</span>
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}
