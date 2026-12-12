// The Chat (docs/MAIN_SCREEN.md: "a plain chat like Claude, one centred column"). It only draws:
// the plan, loading, words and timing come from the Rust chat desk; every line from chatText.ts.
import { WaitingActions } from "./WaitingActions";
import { MorningCard } from "./MorningCard";
import { useEffect, useRef, useState } from "react";
import { datesUseEgypt, HIJRI_QUERY, type DateCard } from "./chat";
import { alsoMoves, dateBig, dateCopy, dateSub, differsLine, fixError, holFoot, holidayLines, hijriText, kindTag, sitesLine, whyLaptop, workingMinus, workingRange } from "./dateText";
import { clearChat, currentChat, onChat, onChatsChanged, openChat, sendChat, stopChat, type Depth, type MoneyAsk, type MoneyCard, type MoneyFix, type SendOpts, type Source, type WebChoice } from "./chat";
import { checkSkill, saveMadeSkill, setSkillOn, skipSkillsOnce, type SkillCheck } from "./skills";
import { CheckCard } from "./SkillsScreen";
import { codeAnswer, fileOpen, looksAnswer, mathsRun, memoryUndo, setPreviewCardEdit, type CodeAsk, type FileDetail, type LooksAsk, type MathsDetail, type MathsReq, type ToolNote, type UsingChip } from "./chat";
import { assistantAnswer, chooseAssistant, deleteAssistant, editCard, listAssistants, THEME_COLORS, THEMES, type Assistant } from "./assistants";
import { asstError, cardDraft, cardRows, lookLine, splitWords, themeName } from "./assistantsText";
import { askLine as officeAsk, failLine, officeLine, progressLine, type OfficeStep } from "./officeText";
import { officeCancel, officeGet, officeOffer, officeStatus, onOffice, type Offer, type OfficeEvent } from "./office";
import { designLine, fileIcon, fileInfo, pageCheck, pageFixed, pageProblem, fileLine, fileWorking, hasCard, moneyAskLines, moneyAskSub } from "./filesText";
import { answerMaths, chatAsk, kindLine, OPS, panelFrom, panelRequest, stepLine, stepsButton, understoodMaths, type Op } from "./mathsText";
import { isMemAsk, memAsk } from "./memText";
import { canMix, lookTitle, mixAnswer, mixChoices, mixedLook, useAnswer } from "./looksText";
import { memoryRestore } from "./memory";
import { correctionAdd } from "./corrections";
import { corrError, usedLines } from "./corrText";
import { checkSums, claudePrompt, clientNames, mask, promptParts, suggestClaude, sumsLine, unmask, type Strength } from "./claudeText";
import { memoryList } from "./memory";
import { excelOpen } from "./connections";
import { canUndo, checkWarns, codeAskFiles, codeAskLine, toolCheckLine, toolDoneLine, toolWorkingLine, mcpKindWords } from "./toolsText";
import { existsName, foldSteps, skillError, skillStepLine, skippedSkills, stepsSummary, usedSkills, withoutSkillBlock } from "./skillsText";
import { HeardBits } from "./ChatHeard";
import { Markdown } from "./markdown";
import { apply, askLine, choiceLabel, moneyAskTitle, moneyBank, moneyCheck, moneyHidesAnswer, moneyMaths, moneyRate, moneyRead, moneyResult, moneySource, moneySteps, busy, checkedLines, citeWarnings, copyLines, copyTag, errorLine, fromSaved, isReport, levelTag, loadingLine, marksKey, metaLine, offerBrain, routeLine, newTurn, PLAN_MAX, planLines, privateLine, reportStats, resendOpts, savedLine, searchingTitle, shownAnswer, sourceLine, stepLines, twoStepLines, webFailedLine, workText, writerLine, webWhy, whyLines, type Turn } from "./chatText";
import { localDigits, t, type Lang } from "./i18n";
import { getView } from "./models";
import { strengthView, type StrengthView } from "./strength";
import { strengthFor } from "./strengthText";
import { attachAddRecent, attachPending, attachPick, attachRecent, attachRemove, onAttach, onDragOver, type AttachView, type OwnDetail, type RecentView } from "./attach";
import { chipLine, chipTag, madeLine, ownDone, ownLines, ownWorking, typeLines, useFilesAsk } from "./ownText";
import { AddAskCard, CitedAnswer, LibNotes, LibraryPicker, PageViewer, viewerAt } from "./LibAnswer";
import { booksIn, libraryAddChips, libraryChoice, libraryChoose, libraryList, libraryOrder, type CiteView, type LibView } from "./library";

/** LIB-U1: "📚 Using Crane manuals · Change" above an answer that read a library. */
function LibUsingLine({ lang, name, live, current, onPick }: { lang: Lang; name: string; live: boolean; current: string | null; onPick: (id: string | null) => void }) {
  const [open, setOpen] = useState(false);
  return (
    <div className="usingline small" data-testid="lib-using">
      <span className="usingchip">{t(lang, "lib.using", { name: "⁨" + name + "⁩" })}</span>
      {live && <> · <button className="link" onClick={() => setOpen(!open)} data-testid="lib-using-change">{t(lang, "lib.change")}</button></>}
      {open && <LibraryPicker lang={lang} current={current} onPick={onPick} onClose={() => setOpen(false)} />}
    </div>
  );
}
// Every research step as lines (R7 combined, Ali's OK 2026-12-05): an "engines" step gives two lines.
const shownSteps = (lang: Lang, st: [string, string][] | undefined) => (st ?? []).flatMap(([k, d]) => stepLines(lang, k, d));
const DEPTHS: { code: Depth | null; icon: string; key: "depth.auto" | "depth.speed" | "depth.balanced" | "depth.deep" }[] = [
  { code: null, icon: "✨", key: "depth.auto" }, { code: "speed", icon: "⚡", key: "depth.speed" },
  { code: "balanced", icon: "⚖", key: "depth.balanced" }, { code: "deep", icon: "🔬", key: "depth.deep" },
];

/** The web sources under an answer, numbered like the answer cites them ([1], [2]). Links are copied,
 *  never opened inside the app's window (that would leave the app). */
function Sources({ lang, list, at, copies }: { lang: Lang; list: Source[]; at?: string; copies?: [number, number][] }) {
  const [copied, setCopied] = useState<number | null>(null);
  const copy = (i: number, url: string) => {
    try { navigator.clipboard.writeText(url).then(() => setCopied(i), () => setCopied(null)); } catch { setCopied(null); }
  };
  return (
    <details className="sources small" open data-testid="web-sources">
      <summary className="mute">{t(lang, "web.sources")}</summary>
      <ol>
        {list.map((s, i) => (
          <li key={i}>
            <span className="num">[{localDigits(lang, String(i + 1))}]</span>
            <div className="grow">
              <div dir="auto">{s.title}</div>
              <div className="mute">{sourceLine(lang, s, at)}{copyTag(lang, copies, i + 1) && <> · <span className="tag t-warn">{copyTag(lang, copies, i + 1)}</span></>}</div>
              {levelTag(lang, s) && (
                <details className="why" data-testid="source-why">
                  <summary><span className={"tag lvl-" + s.level}>{levelTag(lang, s)}</span> <u>{t(lang, "web.whyQ")}</u></summary>
                  <ul>{whyLines(lang, s).map((w, k) => <li key={k} dir="auto">{w}</li>)}</ul>
                </details>
              )}
              <code className="url" dir="ltr">{s.url}</code>
            </div>
            <button className="ghost" type="button" onClick={() => copy(i, s.url)}>{copied === i ? t(lang, "web.copied") : t(lang, "web.copy")}</button>
          </li>
        ))}
      </ol>
    </details>
  );
}

/** U2 (R4): the plan before every Deep search. Ali ticks, edits or adds questions (up to 6), then Start
 *  sends exactly the ticked lines. Nothing is searched before Start. */
function PlanCard({ lang, queries, live, onStart, onNo }: { lang: Lang; queries: string[]; live: boolean; onStart: (lines: string[]) => void; onNo: () => void }) {
  const [rows, setRows] = useState(() => queries.map((q) => ({ text: q, on: true })));
  const lines = planLines(rows);
  const set = (k: number, v: Partial<{ text: string; on: boolean }>) => setRows((rs) => rs.map((r, j) => (j === k ? { ...r, ...v } : r)));
  return (
    <div className="webcard" data-testid="deep-plan">
      <b>🗺 {t(lang, "web.plan.title")}</b>
      <div className="mute small">{t(lang, "web.plan.help")}</div>
      <ul className="plan">
        {rows.map((r, k) => (
          <li key={k} className="row">
            <input type="checkbox" checked={r.on} disabled={!live} onChange={(e) => set(k, { on: e.target.checked })} aria-label={r.text || t(lang, "web.plan.new")} data-testid={"plan-on-" + k} />
            <input className="grow" dir="auto" value={r.text} disabled={!live} placeholder={t(lang, "web.plan.new")} onChange={(e) => set(k, { text: e.target.value })} data-testid={"plan-text-" + k} />
          </li>
        ))}
      </ul>
      <div className="row wrap">
        <button className="gold" disabled={!live || lines.length === 0} onClick={() => onStart(lines)} data-testid="plan-start">{t(lang, "web.plan.start")}</button>
        <button className="ghost" disabled={!live || rows.length >= PLAN_MAX} onClick={() => setRows((rs) => [...rs, { text: "", on: true }])} data-testid="plan-add">{t(lang, "web.plan.add")}</button>
        <button className="ghost" disabled={!live} onClick={onNo} data-testid="web-no">{t(lang, "web.noWeb")}</button>
        {rows.length >= PLAN_MAX && <span className="mute small">{t(lang, "web.plan.max", { n: PLAN_MAX })}</span>}
      </div>
    </div>
  );
}

/** U1 (money, Ali's OK 2026-12-05): code's result with today's web rate. Every line comes from chatText.ts;
 *  "Change" runs the same question again with Ali's pick (no model needed). */
function MoneyBox({ lang, c, live, onPick }: { lang: Lang; c: MoneyCard; live: boolean; onPick: (f: MoneyFix) => void }) {
  const read = moneyRead(lang, c);
  const steps = moneySteps(lang, c);
  return (
    <div className="webcard money" data-testid="money-card">
      {(read || c.read || c.others.length > 0) && (
        <div className="small" data-testid="money-read">
          💡 {read}{c.read && <> <span className="mute" dir="auto">({c.read})</span></>}
          {c.others.length > 0 && <div className="row wrap"><span className="mute">{t(lang, "money.change")}</span>
            {c.others.map((o, k) => <button key={k} className="ghost" disabled={!live} onClick={() => onPick(o.fix)} data-testid={"money-change-" + k}>{choiceLabel(lang, o)}</button>)}</div>}
        </div>
      )}
      <div className="big num" data-testid="money-result">{moneyResult(lang, c)}</div>
      <div className="small">{moneyRate(lang, c)} <span className={c.second ? "ok" : "mute"}>{moneyCheck(lang, c)}</span>{c.old && <> <span className="tag t-warn" data-testid="money-old">{t(lang, "money.old")}</span></>}</div>
      <div className="small mute">{moneySource(lang, c)}</div>
      {steps.length > 0 && <ul className="steps small" data-testid="money-steps">{steps.map((l, k) => <li key={k} dir={lang === "ar" ? "rtl" : "ltr"}>{l}</li>)}</ul>}
      <div className="small" data-testid="money-maths">{moneyMaths(lang, c)}</div>
      {c.bank && <div className="small" data-testid="money-bank">{moneyBank(lang, c)}</div>}
      <div className="mute small">{t(lang, "money.foot")}</div>
    </div>
  );
}

/** U5: the question can be read more than one way: Ali taps the right one (never a guess). */
/** Hijri dates (Ali's OK 2026-12-05, U1–U5): the card Rust worked out. Every line comes from dateText.ts.
 *  "Use Egypt's date" changes only what the card lists (the month, and any neighbour it forces). */
function DateBox({ lang, c, live, onWeb }: { lang: Lang; c: DateCard; live: boolean; onWeb: () => void }) {
  const [used, setUsed] = useState<string | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const [plain, setPlain] = useState(false); // H5: "Without holidays"
  const [days, setDays] = useState(false);  // H5: "Show the days"
  const copy = () => { try { navigator.clipboard.writeText(dateCopy(lang, c)).then(() => setCopied(true), () => setCopied(false)); } catch { setCopied(false); } };
  const useEgypt = () => {
    if (!c.hijri) return;
    datesUseEgypt(c.hijri).then(() => { setUsed(hijriText(lang, c.hijri)); setFailed(null); }).catch((e) => setFailed(fixError(lang, String(e))));
  };
  const big = c.kind === "working" && plain ? t(lang, "date.working", { n: c.without ?? 0 }) : dateBig(lang, c);
  return (
    <div className="webcard datecard" data-testid="date-card" data-kind={c.kind}>
      {c.kind === "today" && c.source === "laptop" && whyLaptop(lang, c.why ?? "") && <p className="warn small" data-testid="date-why">⚠ {whyLaptop(lang, c.why ?? "")}</p>}
      <div className="big num" data-testid="date-big">{big}</div>
      {dateSub(lang, c) && <div className="small" data-testid="date-sub">{dateSub(lang, c)}{c.kind === "today" && c.source === "web" && <> <span className="ok">{sitesLine(lang, c)}</span></>}
        {c.announced && <> <span className="tag t-ok" data-testid="date-announced">{t(lang, "date.announced")}</span></>}</div>}
      {c.expected && (c.kind === "to_greg" || c.kind === "when" || c.kind === "to_hijri") && <div className="small mute" data-testid="date-expected">{t(lang, "date.expected")}</div>}
      {!c.in_table && <div className="small mute">{t(lang, "date.outTable")}</div>}
      {c.kind === "today" && c.source === "laptop" && <div className="small mute">{t(lang, "date.mayDiffer")}</div>}
      {c.kind === "today" && c.laptop && !used && (
        <div className="check bad small" data-testid="date-differs">
          <div>{differsLine(lang, c)}</div>
          {alsoMoves(lang, c.fix) && <div className="mute" data-testid="date-also">{alsoMoves(lang, c.fix)}</div>}
        </div>
      )}
      {used && <p className="ok small" data-testid="date-used">✓ {t(lang, "date.fixed", { date: used })}</p>}
      {failed && <p className="warn small">⚠ {t(lang, "date.fixFailed", { why: failed })}</p>}
      {c.kind === "holidays" && (
        <div className="scroll">
          <table className="holtable small" data-testid="date-holidays">
            <thead><tr><th>{t(lang, "date.col.date")}</th><th>{t(lang, "date.col.day")}</th><th>{t(lang, "date.col.holiday")}</th><th /></tr></thead>
            <tbody>{holidayLines(lang, c.holidays).map((l, k) => (
              <tr key={k}><td className="num">{l.day}</td><td>{l.weekday}</td><td>{l.name}</td><td><span className={"tag " + (l.kind === "fixed" ? "t-av" : l.kind === "moon" ? "t-dl" : "t-ok")}>{kindTag(lang, l.kind)}</span></td></tr>
            ))}</tbody>
          </table>
          <div className="small mute">{holFoot(lang, c)}</div>
        </div>
      )}
      {c.kind === "working" && <>
        <div className="small" data-testid="date-working">{workingRange(lang, c)}</div>
        {!plain && <div className="small">{workingMinus(lang, c)}</div>}
        {days && c.holidays.length > 0 && <div className="small"><b>{t(lang, "date.skippedTitle")}</b><ul className="steps">{holidayLines(lang, c.holidays).map((l, k) => <li key={k}>{l.day} · {l.weekday} · {l.name} <span className="tag t-dl">{kindTag(lang, l.kind)}</span></li>)}</ul></div>}
      </>}
      <div className="row wrap">
        {c.kind === "today" && c.laptop && c.fix.length > 0 && !used && <button className="gold" disabled={!live} onClick={useEgypt} data-testid="date-use-egypt">{t(lang, "date.useEgypt")}</button>}
        {c.kind === "today" && c.source === "laptop" && c.why !== "" && <button className="ghost" disabled={!live} onClick={onWeb} data-testid="date-try-web">{t(lang, "date.tryWeb")}</button>}
        {c.kind === "working" && c.without != null && c.without !== c.count && <button className="ghost" onClick={() => setPlain(!plain)} data-testid="date-without">{t(lang, plain ? "date.withHol" : "date.withoutHol", { n: plain ? c.count ?? 0 : c.without })}</button>}
        {c.kind === "working" && c.holidays.length > 0 && <button className="ghost" onClick={() => setDays(!days)} data-testid="date-days">{t(lang, days ? "date.hideDays" : "date.showDays")}</button>}
        {c.kind !== "holidays" && <button className="ghost" onClick={copy} data-testid="date-copy">{t(lang, copied ? "date.copied" : "date.copy")}</button>}
      </div>
      {c.kind === "today" && c.source === "web" && <ol className="small mute datesites">{c.sites.map((s, k) => <li key={k}><span className="num">[{localDigits(lang, String(k + 1))}]</span> <code dir="ltr">{s}</code></li>)}</ol>}
      {c.kind !== "today" && <div className="mute small">{t(lang, "date.foot")}</div>}
    </div>
  );
}

function MoneyAskBox({ lang, a, live, onPick }: { lang: Lang; a: MoneyAsk; live: boolean; onPick: (f: MoneyFix) => void }) {
  return (
    <div className="webcard ask" data-testid="money-ask">
      <b>❓ {moneyAskTitle(lang, a)}</b>
      <div className="row wrap">{a.choices.map((o, k) => <button key={k} className={k === 0 ? "gold" : "ghost"} disabled={!live} onClick={() => onPick(o.fix)} data-testid={"money-choice-" + k}>{choiceLabel(lang, o)}</button>)}</div>
    </div>
  );
}

/** U1 "Save as PDF": only this report is printed (print CSS hides the rest); the print window is the
 *  app's own (WebView2 on Windows), where "Save as PDF" is picked. Not testable on Linux: checked on the PX13. */
function printReport(el: HTMLElement | null) {
  if (!el) return;
  const done = () => { el.classList.remove("print-me"); document.body.classList.remove("printing"); window.removeEventListener("afterprint", done); };
  try {
    el.classList.add("print-me");
    document.body.classList.add("printing");
    window.addEventListener("afterprint", done);
    window.print();
  } catch { done(); }
}

/** SK-U3 (SC3): under the answer, a chip for each skill the AI read (press → its page) and "Not this skill"
 *  (answers again without it, this question only). After that answer: "Don't use … again" switches it off,
 *  only if Ali presses it (it can be switched on again in Skills). */
function SkillChips({ lang, turn, live, onOpen, onNotThis }: { lang: Lang; turn: Turn; live: boolean; onOpen?: (name: string) => void; onNotThis: (names: string[]) => void }) {
  const used = usedSkills(turn.skills);
  const skipped = skippedSkills(turn.skills);
  const [off, setOff] = useState<string[]>([]);
  return (
    <div className="skchips noprint" data-testid="skill-chips">
      {used.map((n) => (
        <button key={n} className="skchip" dir="ltr" onClick={() => onOpen?.(n)} title={t(lang, "skills.chip.open", { name: n })} data-testid={"skill-chip-" + n}>🧩 {n}</button>
      ))}
      {used.length > 0 && <button className="ghost" disabled={!live} onClick={() => onNotThis(used)} data-testid="skill-not-this">{t(lang, "skills.chip.not")}</button>}
      {skipped.filter((n) => !off.includes(n)).map((n) => (
        <button key={n} className="ghost" onClick={() => setSkillOn(n, false).then(() => setOff((o) => [...o, n]), () => {})} data-testid={"skill-off-" + n}>{t(lang, "skills.notThis.off", { name: "\u2068" + n + "\u2069" })}</button>
      ))}
      {off.map((n) => <span key={n} className="mute small" data-testid={"skill-off-done-" + n}>{t(lang, "skills.notThis.offDone", { name: "\u2068" + n + "\u2069" })}</span>)}
    </div>
  );
}

/** K-U3: the skill the skill creator wrote, checked by code in Rust. Only Ali's tap saves it; a skill
 * with the same name is replaced only after he says so (the old one goes to the skills trash). */
function MadeSkill({ lang, made }: { lang: Lang; made: { name: string; description: string; text: string } }) {
  // SK-U6: the same check card as every other way in; Ali reads it, then saves (or not)
  const [check, setCheck] = useState<SkillCheck | null>(null);
  const [state, setState] = useState<{ done?: boolean; err?: string; gone?: boolean }>({});
  useEffect(() => { checkSkill({ kind: "made", text: made.text }).then((r) => ("check" in r ? setCheck(r.check) : setState({ err: r.err }))); }, [made.text]);
  const save = (replace: boolean) => saveMadeSkill(made.text, replace).then((r) => {
    if ("ok" in r) return setState({ done: true });
    const n = existsName(r.err);
    if (n && check) return setCheck({ ...check, exists: true });
    setState({ err: r.err });
  });
  return (
    <div className="webcard" data-testid="skill-made">
      <b dir="auto">{t(lang, "skills.made", { name: "\u2068" + made.name + "\u2069" })}</b>
      {state.done ? <p className="ok small" data-testid="skill-made-saved">{t(lang, "skills.madeSaved")}</p>
        : state.gone ? null
        : check && <CheckCard lang={lang} check={check} onAdd={save} onCancel={() => setState({ gone: true })} />}
      {state.err && <p className="warn small">{skillError(lang, state.err)}</p>}
    </div>
  );
}

/** X-AI / M-AI: one tool the AI called itself. A newly remembered fact has "Undo" (to memory's trash). */
/** X-U1, X-U2, X-U4: "I understood" + Edit, the answer, how it was checked (approximate in coral),
 *  and the teacher steps each with its own ✓. Used by the chat card and the maths panel. */
function MathsResult({ lang, kind, checked, d, onEdit, onOpen }: { lang: Lang; kind?: string; checked?: boolean; d: MathsDetail; onEdit?: () => void; onOpen?: () => void }) {
  const [steps, setSteps] = useState(false);
  const k = kindLine(lang, kind, checked, d);
  return (
    <div className="mathsres" data-testid="maths-card">
      {d.understood.length > 0 && (
        <div className="small" dir="auto" data-testid="maths-understood">
          {t(lang, "maths.understood")} <span className="eq">{understoodMaths(d)}</span>
          {onEdit && <> · <button className="link" onClick={onEdit} data-testid="maths-edit">{t(lang, "maths.edit")}</button></>}
        </div>
      )}
      {d.answer.length > 0 && <div className="mathsbig eq" dir="ltr" data-testid="maths-answer">{answerMaths(d)}</div>}
      <div className={"small " + (k.warn ? "coral" : "mute")} dir="auto" data-testid="maths-kind">{k.text}</div>
      {(d.steps.length > 0 || onOpen) && (
        <div className="row wrap">
          {d.steps.length > 0 && <button className="ghost small" onClick={() => setSteps(!steps)} aria-expanded={steps} data-testid="maths-steps-btn">{stepsButton(lang, d.steps.length, steps)}</button>}
          {onOpen && <button className="ghost small" onClick={onOpen} data-testid="maths-open">{t(lang, "maths.open")}</button>}
        </div>
      )}
      {steps && (
        <ol className="mathsteps" data-testid="maths-steps">
          {d.steps.map((s, i) => { const l = stepLine(lang, s); return (
            <li key={i} dir="auto"><span>{l.say}</span> {l.ok ? <span className="okmark">✓</span> : <span className="coral">{t(lang, "maths.steps.bad")}</span>}<span className="eq" dir="ltr">{l.math}</span></li>
          ); })}
        </ol>
      )}
    </div>
  );
}

/** X-U3: type or edit maths with buttons (∫, d/dx, lim, matrices), solved by code on the laptop (no AI). */
function MathsPanel({ lang, start, onClose, onToChat }: { lang: Lang; start: MathsReq; onClose: () => void; onToChat: (text: string) => void }) {
  const [f, setF] = useState(() => panelFrom(start));
  const [res, setRes] = useState<{ kind?: string; checked: boolean; d: MathsDetail } | null>(null);
  const [err, setErr] = useState("");
  const [busyP, setBusy] = useState(false);
  const box = useRef<HTMLInputElement>(null);
  const isMatrix = f.op === "det" || f.op === "inverse";
  const put = (s: string) => {
    const el = box.current; const a = el?.selectionStart ?? f.expr.length; const b = el?.selectionEnd ?? f.expr.length;
    setF({ ...f, expr: f.expr.slice(0, a) + s + f.expr.slice(b) });
    setTimeout(() => { el?.focus(); const p = a + (s.endsWith("()") ? s.length - 1 : s.length); el?.setSelectionRange(p, p); });
  };
  const solve = async () => {
    const req = panelRequest(f);
    setErr(""); setRes(null);
    if ("error" in req) { setErr(t(lang, req.error)); return; }
    setBusy(true);
    try {
      const r = await mathsRun(req);
      if (r.refused === "preview") setErr(t(lang, "maths.panel.preview"));
      else if (!r.ok) setErr(t(lang, "maths.panel.refused", { why: r.refused ?? "?" }));
      else setRes({ kind: r.kind, checked: r.checked, d: r.detail });
    } catch (e) {
      setErr(String(e) === "no_helper" ? t(lang, "maths.panel.noHelper") : t(lang, "maths.panel.refused", { why: String(e) }));
    } finally { setBusy(false); }
  };
  return (
    <aside className="mathspanel" role="dialog" aria-label={t(lang, "maths.panel.title")} data-testid="maths-panel" dir={lang === "ar" ? "rtl" : "ltr"}>
      <div className="row"><b className="grow">{t(lang, "maths.panel.title")}</b><button className="ghost small" onClick={onClose} data-testid="maths-close">{t(lang, "maths.panel.close")}</button></div>
      <div className="row wrap" role="group">
        {OPS.map((o) => (
          <button key={o} type="button" className={"chip" + (f.op === o ? " on" : "")} aria-pressed={f.op === o} onClick={() => { setF({ ...f, op: o as Op }); setRes(null); }} data-testid={"maths-op-" + o}>{t(lang, ("maths.op." + o) as never)}</button>
        ))}
      </div>
      {isMatrix ? (
        <label className="small mute">{t(lang, "maths.panel.matrix")}
          <textarea dir="ltr" className="eq" rows={3} value={f.matrix} onChange={(e) => setF({ ...f, matrix: e.target.value })} data-testid="maths-matrix" />
        </label>
      ) : (
        <>
          <label className="small mute">{t(lang, "maths.panel.expr")}
            <input ref={box} dir="ltr" className="eq" value={f.expr} onChange={(e) => setF({ ...f, expr: e.target.value })} onKeyDown={(e) => { if (e.key === "Enter") solve(); }} data-testid="maths-expr" />
          </label>
          <div className="row wrap">
            {["√()", "^", "π", "∞", "(", ")", "="].map((s) => <button key={s} type="button" className="ghost small" onClick={() => put(s === "√()" ? "sqrt()" : s)} data-testid={"maths-put-" + s}>{s}</button>)}
          </div>
          <div className="row wrap small">
            {f.op !== "evaluate" && <label>{t(lang, "maths.panel.var")} <input dir="ltr" className="eq tiny" value={f.v} placeholder="x" onChange={(e) => setF({ ...f, v: e.target.value })} /></label>}
            {f.op === "integrate" && <><label>{t(lang, "maths.panel.from")} <input dir="ltr" className="eq tiny" value={f.from} onChange={(e) => setF({ ...f, from: e.target.value })} data-testid="maths-from" /></label>
              <label>{t(lang, "maths.panel.to")} <input dir="ltr" className="eq tiny" value={f.to} onChange={(e) => setF({ ...f, to: e.target.value })} data-testid="maths-to" /></label></>}
            {f.op === "limit" && <label>{t(lang, "maths.panel.at")} <input dir="ltr" className="eq tiny" value={f.at} placeholder="0" onChange={(e) => setF({ ...f, at: e.target.value })} data-testid="maths-at" /></label>}
          </div>
        </>
      )}
      <div className="row wrap">
        <button className="gold" onClick={solve} disabled={busyP} data-testid="maths-solve">{t(lang, "maths.panel.solve")}</button>
        {res && <button className="ghost" onClick={() => { const r = panelRequest(f); if (!("error" in r)) onToChat(chatAsk(r)); }} data-testid="maths-tochat">{t(lang, "maths.panel.toChat")}</button>}
      </div>
      {busyP && <p className="mute small">{t(lang, "maths.panel.working")}</p>}
      {err && <p className="coral small" data-testid="maths-error">{err}</p>}
      {res && <MathsResult lang={lang} kind={res.kind} checked={res.checked} d={res.d} />}
      <p className="mute small">{t(lang, "maths.panel.sub")}</p>
    </aside>
  );
}

/** DOC-U4: "Get LibreOffice" → the size and licence → Download / Not now → progress → ready. Asks first, always. */
function OfficeOffer({ lang, why }: { lang: Lang; why: string }) {
  const [step, setStep] = useState<OfficeStep>("offer");
  const [offer, setOffer] = useState<Offer | null>(null);
  const [ev, setEv] = useState<OfficeEvent | null>(null);
  const [err, setErr] = useState("");
  useEffect(() => {
    let off: (() => void) | null = null;
    let live = true;
    onOffice((e) => { if (!live) return; setEv(e); setStep(e.phase === "ready" ? "ready" : e.phase === "failed" ? "failed" : "downloading"); if (e.phase === "failed") setErr(e.error); })
      .then((f) => { if (live) off = f; else f(); });
    officeStatus().then((s) => { if (live && s.busy) setStep("downloading"); });
    return () => { live = false; off?.(); };
  }, []);
  const line = officeLine(lang, why);
  if (step === "hidden" || !line) return null;
  const ask = () => { setErr(""); setStep("reading"); officeOffer().then((o) => { setOffer(o); setStep("ask"); }, (e) => { setErr(String(e)); setStep("failed"); }); };
  const go = () => { if (!offer) return; setStep("downloading"); setEv({ phase: "downloading", have: 0, total: offer.size, error: "" }); officeGet(offer).catch((e) => { setErr(String(e)); setStep("failed"); }); };
  return (
    <div className="officeoffer small" data-testid="office-offer" dir="auto">
      {step === "offer" && <><div className="mute">{line}</div>{why === "office_missing" && <button className="ghost" onClick={ask} data-testid="office-get">{t(lang, "office.get")}</button>}</>}
      {step === "reading" && <div className="mute">{t(lang, "office.reading")}</div>}
      {step === "ask" && offer && (
        <><div data-testid="office-ask">{officeAsk(lang, offer)}</div>
          <div className="row"><button className="gold" onClick={go} data-testid="office-download">{t(lang, "office.download")}</button>
            <button className="ghost" onClick={() => setStep("hidden")} data-testid="office-notnow">{t(lang, "office.notNow")}</button></div></>
      )}
      {step === "downloading" && ev && (
        <><div data-testid="office-progress">{progressLine(lang, ev)}</div>
          <progress max={ev.total || 1} value={ev.have} />
          <button className="ghost" onClick={() => { officeCancel(); }} data-testid="office-cancel">{t(lang, "office.cancel")}</button></>
      )}
      {step === "ready" && <div className="check" data-testid="office-ready">{t(lang, "office.ready")}</div>}
      {step === "failed" && <><div className="coral" data-testid="office-failed">{failLine(lang, err)}</div><button className="ghost" onClick={ask} data-testid="office-retry">{t(lang, "office.tryAgain")}</button></>}
    </div>
  );
}

/** F-U1: the file card: icon, name, what code checked, Open / Folder. */
function FileCard({ lang, f }: { lang: Lang; f: FileDetail }) {
  const [err, setErr] = useState("");
  const ic = fileIcon(f.kind);
  const info = fileInfo(lang, f);
  const pc = pageCheck(lang, f);
  const fixed = pageFixed(lang, f);
  const dl = f.design ? designLine(lang, f.design) : null;
  const open = (folder: boolean) => { setErr(""); fileOpen(f.path, folder).catch((e) => setErr(t(lang, "files.openFailed", { why: String(e) }))); };
  return (
    <div className="filecard" data-testid="file-card">
      {f.pictures?.length ? (
        <div className={"filepages" + (f.kind === "pptx" ? " slides" : "")} data-testid="file-pages">{f.pictures.slice(0, 4).map((src, i) => <img key={i} src={src} alt={t(lang, f.kind === "pptx" ? "files.slidesAlt" : "files.pagesAlt", { n: String(i + 1) })} />)}</div>
      ) : <div className="fileic" style={{ background: ic.color }} aria-hidden="true">{ic.text}</div>}
      <div className="grow">
        <div className="filename" dir="auto" data-testid="file-name">{f.name}</div>
        <div className={"small " + (info.warn ? "coral" : "mute")} dir="auto" data-testid="file-info">{info.text}</div>
        {f.failed.length > 0 && (
          <ul className="small coral lines" data-testid="file-failed"><li>{t(lang, "files.failedTitle")}</li>{f.failed.slice(0, 5).map(([w, fo, why]) => <li key={w} dir="ltr">{w} {fo} → {why}</li>)}</ul>
        )}
        {pc && <div className={"small " + (pc.warn ? "coral" : "check")} dir="auto" data-testid="file-pagecheck">{pc.text}</div>}
        {pc?.warn && <ul className="small coral lines" data-testid="file-problems">{(f.problems ?? []).slice(0, 5).map((x, i) => <li key={i} dir="auto">{pageProblem(lang, x)}</li>)}</ul>}
        {dl && <div className={"small " + (dl.warn ? "coral" : "check")} dir="auto" data-testid="file-design">{dl.text}</div>}
        {f.design && f.design.problems.length > 0 && <ul className={"small lines " + (dl?.warn ? "coral" : "mute")} data-testid="file-design-problems">{f.design.problems.slice(0, 5).map((x, i) => <li key={i} dir="auto">{pageProblem(lang, x)}</li>)}</ul>}
        {fixed && <div className="small mute" dir="auto" data-testid="file-fixed">{fixed}</div>}
        {f.office && <OfficeOffer lang={lang} why={f.office} />}
        {f.design && (
          <details className="small designfold" data-testid="file-brief">
            <summary>{t(lang, "files.design.title")}</summary>
            <div dir="auto">{t(lang, "files.design.brief", { theme: f.design.theme, mood: f.design.mood || "–" })}</div>
            <div className="swatches">{f.design.colors.slice(0, 5).map((c) => <i key={c} style={{ background: c }} title={c} />)}</div>
            <div dir="auto">{t(lang, "files.design.fonts2", { f: f.design.fonts.join(", ") })} · {t(lang, "files.design.motif", { m: f.design.motif })}</div>
            <div dir="auto">{t(lang, "files.design.layouts", { l: f.design.layouts.join(" → ") })}</div>
            {f.design.changed.length > 0 && <div dir="auto">{t(lang, "files.design.changed", { c: f.design.changed.join("; ") })}</div>}
          </details>
        )}
        {err && <div className="small coral">{err}</div>}
      </div>
      <button className="gold" onClick={() => open(false)} data-testid="file-open">{t(lang, "files.open")}</button>
      <button className="ghost" onClick={() => open(true)} data-testid="file-folder">{t(lang, "files.folder")}</button>
    </div>
  );
}

/** DOC-U5 (U8): the result card for Ali's own files: the new copies, their pages, what code checked. */
function OwnCard({ lang, o }: { lang: Lang; o: OwnDetail }) {
  const [err, setErr] = useState("");
  const { info, check } = ownLines(lang, o);
  const open = (path: string, folder: boolean) => { setErr(""); fileOpen(path, folder).catch((e) => setErr(t(lang, "files.openFailed", { why: String(e) }))); };
  const first = o.made[0];
  if (!first) return null;
  const pics = o.made.flatMap((m) => m.pictures).slice(0, 4);
  return (
    <div className="filecard owncard" data-testid="own-card">
      {pics.length ? <div className="filepages" data-testid="own-pages">{pics.map((src, i) => <img key={i} src={src} alt={t(lang, "files.pagesAlt", { n: String(i + 1) })} />)}</div>
        : <div className="fileic" style={{ background: fileIcon(first.kind).color }} aria-hidden="true">{fileIcon(first.kind).text}</div>}
      <div className="grow">
        {o.made.map((m) => (
          <div key={m.name} className="row ownmade">
            <span className="filename" dir="auto" data-testid="own-name">{madeLine(lang, m)}</span>
            <button className="ghost small" onClick={() => open(m.path, false)} data-testid="own-open">{t(lang, "files.open")}</button>
          </div>
        ))}
        <div className="small mute" dir="auto" data-testid="own-info">{info}</div>
        {check && <div className="small check" dir="auto" data-testid="own-check">{check}</div>}
        {first.office && <OfficeOffer lang={lang} why={first.office} />}
        {err && <div className="small coral">{err}</div>}
      </div>
      <button className="ghost" onClick={() => open(first.path, true)} data-testid="own-folder">{t(lang, "files.folder")}</button>
    </div>
  );
}

function ToolLine({ lang, note, done, onMaths }: { lang: Lang; note: ToolNote; done: boolean; onMaths?: (req: MathsReq) => void }) {
  const [undo, setUndo] = useState<"" | "done" | "failed">("");
  if (!done) return <li className="mute" dir={lang === "ar" ? "rtl" : "ltr"}>{note.tool === "make_file" ? fileWorking(lang, note) : note.tool === "own_file" ? ownWorking(lang, note) : toolWorkingLine(lang, note)}</li>;
  if (note.tool === "own_file") {
    return (
      <li dir={lang === "ar" ? "rtl" : "ltr"} className={note.own ? "mathsli" : note.ok ? undefined : "warn"} data-testid="tool-own_file">
        {note.own ? <OwnCard lang={lang} o={note.own} /> : ownDone(lang, note)}
      </li>
    );
  }
  if (note.tool === "excel_folder") {
    // X2: every place a value came from, each with Open (only files inside the Excel folder open)
    return (
      <li dir={lang === "ar" ? "rtl" : "ltr"} className={note.ok ? undefined : "warn"} data-testid="tool-excel_folder">
        {toolDoneLine(lang, note)}
        {note.ok && (note.excel?.sources.length ?? 0) > 0 && (
          <ul className="xl-src">{note.excel!.sources.slice(0, 8).map((x, i) => (
            <li key={i}><span dir="ltr">{x.file} › {x.sheet}{x.cell ? " › " + x.cell : ""}</span> <button className="link" onClick={() => { excelOpen(x.file).catch(() => {}); }} data-testid="xl-open">{t(lang, "tools.excel.open")}</button></li>
          ))}</ul>
        )}
      </li>
    );
  }
  if (note.tool === "make_file") {
    return (
      <li dir={lang === "ar" ? "rtl" : "ltr"} className={hasCard(note) ? "mathsli" : note.output === "formulas_failed" ? "mute" : "warn"} data-testid="tool-make_file">
        {hasCard(note) ? <FileCard lang={lang} f={note.file!} /> : fileLine(lang, note)}
      </li>
    );
  }
  if (note.tool === "maths" && note.ok && note.maths) {
    const req = note.maths.req;
    return (
      <li dir={lang === "ar" ? "rtl" : "ltr"} className="mathsli" data-testid="tool-maths">
        <MathsResult lang={lang} kind={note.kind} checked={note.checked} d={note.maths} onEdit={onMaths && (() => onMaths(req))} onOpen={onMaths && (() => onMaths(req))} />
      </li>
    );
  }
  const warn = !note.ok;
  return (
    <li dir={lang === "ar" ? "rtl" : "ltr"} className={warn ? "warn" : undefined} data-testid={"tool-" + note.tool}>
      {undo === "done" ? t(lang, note.tool === "forget" ? "facts.forgetUndone" : note.tool === "save_assistant" ? "tools.save_assistant.undone" : "tools.remember.undone") : toolDoneLine(lang, note)}
      {canUndo(note) && undo !== "done" && (
        <> · <button className="link" data-testid="tool-undo" onClick={() => (note.tool === "forget" ? Promise.all((note.forgot ?? []).map(memoryRestore)) : note.tool === "save_assistant" ? deleteAssistant(note.group!) : memoryUndo(note.memory_id!)).then(() => setUndo("done"), () => setUndo("failed"))}>{t(lang, "tools.remember.undo")}</button></>
      )}
      {undo === "failed" && <span className="warn"> · {t(lang, "tools.remember.undoFailed")}</span>}
      {note.code && (
        <details className="codebox" data-testid="code-details">
          <summary className="mute">{t(lang, "tools.code.show")}</summary>
          <div className="mute small">{t(lang, "tools.code.code")}</div>
          <pre dir="ltr" className="codepre" data-testid="code-text">{note.code.code}</pre>
          {note.code.stdout && (<><div className="mute small">{t(lang, "tools.code.output")}</div><pre dir="auto" className="codepre" data-testid="code-out">{note.code.stdout}</pre></>)}
          {note.code.stderr && (<><div className="mute small">{t(lang, "tools.code.errors")}</div><pre dir="ltr" className="codepre warn">{note.code.stderr}</pre></>)}
          {note.code.saved.length > 0 && (<><div className="mute small">{t(lang, "tools.code.savedTo")}</div><ul className="lines">{note.code.saved.map((p) => <li key={p} dir="ltr">{p}</li>)}</ul></>)}
          {note.code.not_saved.length > 0 && <div className="mute small">{t(lang, "tools.code.notSaved")}: {note.code.not_saved.join(", ")}</div>}
        </details>
      )}
    </li>
  );
}

/** DS2b: "Save this as an assistant?" — Save, Change (edit the fields first), Not now. Nothing is saved
 *  before Save; Ali's own changes are checked by Rust and used instead of the AI's draft. */
function AssistantCard({ lang, ask }: { lang: Lang; ask: CodeAsk }) {
  const [sent, setSent] = useState(false);
  const [edit, setEdit] = useState<null | { name: string; theme: string; answers: string; words: string }>(null);
  const [err, setErr] = useState("");
  const answer = (allow: boolean) => { setSent(true); codeAnswer(ask.id, allow); };
  const save = async () => {
    if (!edit) return answer(true);
    const a = { id: "", name: edit.name, theme: edit.theme, answers: edit.answers, used_when: splitWords(edit.words), on: true, uses: 0, created_ms: 0 };
    const r = await editCard(a);
    if ("err" in r) return setErr(asstError(lang, r.err));
    setPreviewCardEdit({ name: a.name, theme: a.theme, answers: a.answers, used_when: a.used_when }); // browser preview only; the app uses Rust's copy
    answer(true);
  };
  const d = cardDraft(ask);
  return (
    <div className="webcard ask asstcard" role="alertdialog" data-testid="asst-card">
      <b>⭐ {t(lang, "card.title")}</b>
      {edit ? (
        <div className="asstform">
          <label>{t(lang, "asst.name")}<input value={edit.name} onChange={(e) => setEdit({ ...edit, name: e.target.value })} dir="auto" data-testid="card-name" /></label>
          <label>{t(lang, "asst.look")}<select value={edit.theme} onChange={(e) => setEdit({ ...edit, theme: e.target.value })} data-testid="card-theme">{THEMES.map((th) => <option key={th} value={th}>{themeName(lang, th)}</option>)}</select></label>
          <label>{t(lang, "asst.answers")}<input value={edit.answers} onChange={(e) => setEdit({ ...edit, answers: e.target.value })} dir="auto" /></label>
          <label>{t(lang, "asst.usedWhen")}<input value={edit.words} onChange={(e) => setEdit({ ...edit, words: e.target.value })} dir="auto" data-testid="card-words" /></label>
        </div>
      ) : (
        <dl className="brief asstbrief" data-testid="asst-card-rows">{cardRows(lang, ask).map(([k, v]) => <div key={k}><dt>{k}</dt><dd dir="auto">{v}</dd></div>)}</dl>
      )}
      {err && <p className="warn small">{err}</p>}
      <div className="row wrap">
        <button className="gold" disabled={sent} onClick={save} data-testid="card-save">{t(lang, "card.save")}</button>
        {!edit && <button className="ghost" disabled={sent} onClick={() => setEdit({ name: d.name, theme: d.theme, answers: d.answers, words: d.used_when.join(", ") })} data-testid="card-change">{t(lang, "card.change")}</button>}
        <button className="ghost" disabled={sent} onClick={() => answer(false)} data-testid="card-notnow">{t(lang, "card.notNow")}</button>
      </div>
    </div>
  );
}

/** DS2c: "Using: Crane quotes · Gulf clients · Change". Change picks another assistant (or none, or
 *  let the app choose) for this chat, from the next message. */
function UsingLine({ lang, chip, live }: { lang: Lang; chip: UsingChip; live: boolean }) {
  const [open, setOpen] = useState(false);
  const [list, setList] = useState<Assistant[]>([]);
  const [next, setNext] = useState("");
  const pick = (id: string | null, auto = false, name = "") => {
    chooseAssistant(id, auto).then(() => { setOpen(false); setNext(auto ? t(lang, "using.nextAuto") : id ? t(lang, "using.next", { name }) : t(lang, "using.nextNone")); });
  };
  return (
    <div className="usingline small" data-testid="using">
      <span className="usingchip" title={lookLine(lang, chip.theme)}><span className="sw" style={{ background: (THEME_COLORS[chip.theme] ?? THEME_COLORS.nile)[1] }} />{t(lang, "using.line", { name: "⁨" + chip.name + "⁩" })}</span>
      {live && <> · <button className="link" onClick={() => { setOpen(!open); listAssistants().then((l) => setList(l.filter((a) => a.on))); }} data-testid="using-change">{t(lang, "using.change")}</button></>}
      {next && <span className="mute"> · {next}</span>}
      {open && (
        <div className="usingmenu" role="menu" data-testid="using-menu">
          {list.map((a) => <button key={a.id} role="menuitem" className={"feat" + (a.id === chip.id ? " on" : "")} onClick={() => pick(a.id, false, a.name)} dir="auto">{a.name}</button>)}
          <button role="menuitem" className="feat" onClick={() => pick(null, true)}>{t(lang, "using.auto")}</button>
          <button role="menuitem" className="feat" onClick={() => pick(null)} data-testid="using-none">{t(lang, "using.none")}</button>
        </div>
      )}
    </div>
  );
}

/** DS3/DS3b: the deck's first slide in three looks (pictures of the real slides). Nothing is made until
 *  Ali taps Use this; Mix and 3 more show new pictures first. Rust checks the answer against the screen. */
let lastMix = "";
function LooksCard({ lang, ask }: { lang: Lang; ask: LooksAsk }) {
  const [sent, setSent] = useState("");
  const [mixing, setMixing] = useState(false);
  const mc = mixChoices(lang, ask.looks);
  const [col, setCol] = useState(mc.colours[0]?.[0] ?? "");
  const [sty, setSty] = useState(mc.styles[1]?.[0] ?? mc.styles[0]?.[0] ?? "");
  const go = (answer: string, line: string) => { setSent(line); looksAnswer(ask.id, answer); };
  const mixFirst = lastMix !== "" && ask.looks[0]?.look === lastMix; // only right after Ali asked for this mix
  return (
    <div className="webcard ask lookscard" role="alertdialog" data-testid="looks-card">
      <b>🎨 {t(lang, mixFirst ? "looks.titleMix" : "looks.title")}</b>
      <div className="looksgrid">
        {ask.looks.map((l, i) => (
          <figure key={l.look} className={"lookopt" + (i === 0 ? " first" : "")} data-testid={"look-" + i}>
            {l.picture
              ? <img src={l.picture} alt={t(lang, "looks.alt", { n: String(i + 1), name: l.label })} />
              : <div className="lookswatch" aria-hidden="true">{l.colors.map((c) => <span key={c} style={{ background: c }} />)}</div>}
            <figcaption>
              <span dir="auto" data-testid={"look-title-" + i}>{lookTitle(lang, i, l)}</span>
              <span className="mute small" dir="ltr">{l.fonts.join(" · ")}</span>
            </figcaption>
            <button className={i === 0 ? "gold" : "ghost"} disabled={!!sent} onClick={() => go(useAnswer(l.look), t(lang, "looks.sent", { name: lookTitle(lang, i, l).replace(/^\d+ · /, "") }))} data-testid={"look-use-" + i}>{t(lang, "looks.use")}</button>
          </figure>
        ))}
      </div>
      {!sent && (
        <div className="row wrap">
          {canMix(ask.looks) && <button className="ghost" aria-expanded={mixing} onClick={() => setMixing(!mixing)} data-testid="looks-mix">{t(lang, "looks.mix")}</button>}
          {ask.more && <button className="ghost" onClick={() => go("more", t(lang, "looks.sentMore"))} data-testid="looks-more">{t(lang, "looks.more")}</button>}
        </div>
      )}
      {mixing && !sent && (
        <div className="row wrap mixrow" data-testid="looks-mixrow">
          <label>{t(lang, "looks.colours")} <select value={col} onChange={(e) => setCol(e.target.value)} data-testid="looks-mix-colours">{mc.colours.map(([p, n]) => <option key={p} value={p}>{n}</option>)}</select></label>
          <label>{t(lang, "looks.style")} <select value={sty} onChange={(e) => setSty(e.target.value)} data-testid="looks-mix-style">{mc.styles.map(([p, n]) => <option key={p} value={p}>{n}</option>)}</select></label>
          <button className="gold" onClick={() => { lastMix = mixedLook(col, sty); go(mixAnswer(col, sty), t(lang, "looks.sentMix")); }} data-testid="looks-mix-go">{t(lang, "looks.showMix")}</button>
        </div>
      )}
      {sent && <p className="mute small" dir="auto" data-testid="looks-sent">{sent}</p>}
    </div>
  );
}

/** DS2c: two assistants fit equally; the answer waits for Ali's pick. */
function WhichAssistant({ lang, ask }: { lang: Lang; ask: { id: number; options: [string, string][] } }) {
  const [sent, setSent] = useState(false);
  const go = (pick: string | null) => { setSent(true); assistantAnswer(ask.id, pick); };
  return (
    <div className="webcard ask" role="alertdialog" data-testid="asst-which">
      <b>⭐ {t(lang, "using.which")}</b>
      <div className="row wrap">
        {ask.options.map(([id, name], i) => <button key={id} className={i === 0 ? "gold" : "ghost"} disabled={sent} onClick={() => go(id)} dir="auto" data-testid={"asst-which-" + id}>{name}</button>)}
        <button className="ghost" disabled={sent} onClick={() => go(null)} data-testid="asst-which-none">{t(lang, "using.neither")}</button>
      </div>
    </div>
  );
}

/** C-U2: the code wants the internet or to save files. Only Ali's tap lets it; the turn waits. */
function CodeAskCard({ lang, ask, onOtherFiles }: { lang: Lang; ask: CodeAsk; onOtherFiles?: () => void }) {
  const [show, setShow] = useState(false);
  const [sent, setSent] = useState(false);
  const answer = (allow: boolean) => { setSent(true); codeAnswer(ask.id, allow); };
  if (ask.why === "assistant") return <AssistantCard lang={lang} ask={ask} />;
  if (ask.why === "use_files") {
    // U5: a file Ali named in words, found in Documents/Super App: nothing is touched before this tap
    const u = useFilesAsk(lang, ask);
    return (
      <div className="webcard ask" role="alertdialog" data-testid="own-ask">
        <b dir="auto">{u.title}</b>
        <ul className="lines" data-testid="own-ask-files">{u.files.map((f, i) => <li key={i} dir="auto"><span className="chiptag" style={{ background: fileIcon(ask.files[i][0].split(".").pop()?.toLowerCase() ?? "").color }}>{chipTag(ask.files[i][0].split(".").pop()?.toLowerCase() ?? "other")}</span> {f}</li>)}</ul>
        <div className="row wrap">
          <button className="gold" disabled={sent} onClick={() => answer(true)} data-testid="own-ask-yes">{u.yes}</button>
          <button className="ghost" disabled={sent} onClick={() => { answer(false); onOtherFiles?.(); }} data-testid="own-ask-other">{t(lang, "own.ask.other")}</button>
        </div>
      </div>
    );
  }
  if (isMemAsk(ask)) {
    // M-U2 (a price: remember it?) and M-U4 (forget these facts?): nothing changes before this tap
    const m = memAsk(lang, ask);
    return (
      <div className="webcard ask" role="alertdialog" data-testid={"mem-ask-" + ask.why}>
        <b dir="auto">{m.title}</b>
        <ul className="lines memasklist" data-testid="mem-ask-lines">{m.lines.map((l, i) => <li key={i} dir="auto" className="num">{l}</li>)}</ul>
        <div className="row wrap">
          <button className={ask.why === "price" ? "gold" : "ghost coralbtn"} disabled={sent} onClick={() => answer(true)} data-testid="mem-ask-yes">{m.yes}</button>
          <button className={ask.why === "price" ? "ghost" : "gold"} disabled={sent} onClick={() => answer(false)} data-testid="mem-ask-no">{m.no}</button>
        </div>
      </div>
    );
  }
  if (ask.why === "site") {
    // LC3: steps on one of Ali's sites that send, submit, sign up, order, confirm or delete: listed exactly, once
    const [site, ...what] = ask.purpose.split(" · ");
    return (
      <div className="webcard ask" role="alertdialog" data-testid="site-ask">
        <b dir="auto">{t(lang, "site.ask.title", { site, what: what.join(" · ") })}</b>
        <div className="small mute">{t(lang, "site.ask.sub")}</div>
        <pre dir="auto" className="codepre" data-testid="site-ask-steps">{ask.code}</pre>
        <div className="row wrap">
          <button className="gold" disabled={sent} onClick={() => answer(true)} data-testid="site-ask-yes">{t(lang, "mcp.ask.allow")}</button>
          <button className="ghost" disabled={sent} onClick={() => answer(false)} data-testid="site-ask-no">{t(lang, "mcp.ask.no")}</button>
        </div>
      </div>
    );
  }
  if (ask.why === "mcp") {
    // MC1: an outside tool wants to change something: exactly what will be sent, once, only on this tap
    const [tool, ...rest] = ask.purpose.split(" · ");
    return (
      <div className="webcard ask" role="alertdialog" data-testid="mcp-ask">
        <b dir="auto">{t(lang, "mcp.ask.title", { tool, action: rest.join(" · ") })}</b>
        <div className="small mute">{t(lang, "mcp.ask.sub", { kind: mcpKindWords(lang, ask.facts?.[0]?.[0] ?? "") })}</div>
        <pre dir="ltr" className="codepre" data-testid="mcp-ask-args">{ask.code}</pre>
        <div className="row wrap">
          <button className="gold" disabled={sent} onClick={() => answer(true)} data-testid="mcp-ask-yes">{t(lang, "mcp.ask.allow")}</button>
          <button className="ghost" disabled={sent} onClick={() => answer(false)} data-testid="mcp-ask-no">{t(lang, "mcp.ask.no")}</button>
        </div>
      </div>
    );
  }
  if (ask.why === "money") {
    // F-U3: the numbers code worked out come first; nothing is saved before this tap
    return (
      <div className="webcard ask" role="alertdialog" data-testid="file-money">
        <b dir="auto">{t(lang, "files.ask.title")}</b>
        <div className="small mute" dir="auto">{moneyAskSub(lang, ask)}</div>
        <table className="moneytable small" data-testid="file-money-lines"><tbody>
          {moneyAskLines(ask).map(([label, value], i) => <tr key={i} className={i === (ask.money?.length ?? 0) - 1 ? "total" : undefined}><td dir="auto">{label}</td><td className="num" dir="ltr">{value}</td></tr>)}
        </tbody></table>
        <div className="row wrap">
          <button className="gold" disabled={sent} onClick={() => answer(true)} data-testid="file-money-yes">{t(lang, "files.ask.yes")}</button>
          <button className="ghost" disabled={sent} onClick={() => answer(false)} data-testid="file-money-edit">{t(lang, "files.ask.edit")}</button>
        </div>
      </div>
    );
  }
  return (
    <div className="webcard" role="alertdialog" data-testid="code-ask">
      <b dir="auto">{codeAskLine(lang, ask)}</b>
      {ask.files.length > 0 && <ul className="lines">{codeAskFiles(ask).map((f) => <li key={f} dir="ltr">{f}</li>)}</ul>}
      {show && <pre dir="ltr" className="codepre" data-testid="code-ask-code">{ask.code}</pre>}
      <div className="row wrap">
        <button className="gold" disabled={sent} onClick={() => answer(true)} data-testid="code-allow">{t(lang, "tools.code.allow")}</button>
        <button className="ghost" onClick={() => setShow(!show)} data-testid="code-show">{t(lang, show ? "tools.code.hideCode" : "tools.code.showCode")}</button>
        <button className="ghost" disabled={sent} onClick={() => answer(false)} data-testid="code-no">{t(lang, "tools.code.no")}</button>
      </div>
    </div>
  );
}

/** DOC-U5 (U2/U6): one file or folder chip (× removes it from the type box before Send). */
/** Copy text; if the browser refuses, select it so Ctrl+C works (Q-U4 fallback). */
function copyOrSelect(text: string, el: HTMLElement | null): Promise<boolean> {
  const select = () => { if (!el) return false; const r = document.createRange(); r.selectNodeContents(el); const sel = window.getSelection(); sel?.removeAllRanges(); sel?.addRange(r); if (el instanceof HTMLTextAreaElement) el.select(); return false; };
  try { return navigator.clipboard.writeText(text).then(() => true, select); } catch { return Promise.resolve(select()); }
}

/** Q-U3–Q-U5: the prompt for Claude (written by code, names and prices hidden by default), Copy prompt with a
 *  select fallback, Edit, and the box for Claude's answer: code checks its sums; Save as a correction. */
function ClaudeCard({ lang, turn, why, strength, onClose, onOpenCorrections }: { lang: Lang; turn: Turn; why: "weak" | "check" | null; strength?: Strength | null; onClose: () => void; onOpenCorrections?: () => void }) {
  const [names, setNames] = useState<string[]>([]);
  const [hide, setHide] = useState(true);
  const [edit, setEdit] = useState<string | null>(null);
  const [copied, setCopied] = useState<"" | "yes" | "select">("");
  const [pasted, setPasted] = useState("");
  const [saved, setSaved] = useState(false);
  const [err, setErr] = useState("");
  const box = useRef<HTMLElement | null>(null);
  useEffect(() => { memoryList("").then((v) => setNames(clientNames(v.facts))).catch(() => setNames([])); }, []);
  const raw = claudePrompt(lang, turn, why, strength);
  const m = hide ? mask(raw, names) : { text: raw, hidden: [] };
  const text = edit ?? m.text;
  const copy = () => copyOrSelect(text, box.current).then((ok) => setCopied(ok ? "yes" : "select"));
  const back = unmask(pasted, m.hidden);
  const sums = pasted.trim() ? sumsLine(lang, checkSums(back.text)) : null;
  const save = () => correctionAdd(turn.user, shownAnswer(lang, turn), back.text).then(() => { setSaved(true); setErr(""); }).catch((e) => setErr(corrError(lang, String(e))));
  return (
    <div className="claudecard noprint" data-testid="claude-card">
      <div className="row wrap"><b className="grow">{t(lang, "claude.title")}</b><button className="link corrbtn small" onClick={onClose} data-testid="claude-close">{t(lang, "claude.close")}</button></div>
      <div className="mute small">{t(lang, "claude.sub")}</div>
      <label className="switch small"><input type="checkbox" role="switch" checked={hide} onChange={(e) => { setHide(e.target.checked); setEdit(null); }} data-testid="claude-hide" /> {t(lang, "claude.hide")}</label>
      {edit === null ? (
        <pre className="claudeprompt" dir="auto" ref={(el) => { box.current = el; }} data-testid="claude-prompt">{promptParts(text, m.hidden).map((p, k) => p.label ? <mark key={k}>{p.text}</mark> : <span key={k}>{p.text}</span>)}</pre>
      ) : (
        <textarea className="claudeprompt" dir="auto" rows={12} value={edit} onChange={(e) => setEdit(e.target.value)} ref={(el) => { box.current = el; }} data-testid="claude-edit-box" />
      )}
      <div className="row wrap">
        <button className="gold" onClick={copy} data-testid="claude-copy">{copied === "yes" ? "✓ " + t(lang, "claude.copied") : t(lang, "claude.copyPrompt")}</button>
        {edit === null && <button className="ghost" onClick={() => setEdit(m.text)} data-testid="claude-edit">{t(lang, "claude.edit")}</button>}
      </div>
      {copied === "select" && <p className="small warn" data-testid="claude-select">{t(lang, "claude.selectNow")}</p>}
      <textarea dir="auto" rows={3} value={pasted} onChange={(e) => { setPasted(e.target.value); setSaved(false); }} placeholder={t(lang, "claude.paste")} aria-label={t(lang, "claude.paste")} data-testid="claude-paste" />
      {pasted.trim() && back.restored > 0 && <p className="small mute" data-testid="claude-restored">{back.restored === 1 ? t(lang, "claude.restored1") : t(lang, "claude.restored", { n: back.restored })}</p>}
      {sums && <p className={"small " + (sums.ok ? "ok" : "warn")} data-testid="claude-sums">{sums.text}</p>}
      {pasted.trim() && (saved
        ? <p className="small ok" data-testid="claude-saved">{t(lang, "claude.saved")}{onOpenCorrections && <> <button className="link corrbtn" onClick={onOpenCorrections}>{t(lang, "corr.open")}</button></>}</p>
        : <div className="row wrap"><button className="ghost" onClick={save} data-testid="claude-save">📘 {t(lang, "claude.save")}</button></div>)}
      {err && <p className="warn small">⚠ {err}</p>}
    </div>
  );
}

/** Q-U2: under every finished answer: Copy and Ask Claude (Q-U1 adds the coral line when it is worth it). */
function AnswerActions({ lang, turn, strength, onOpenCorrections }: { lang: Lang; turn: Turn; strength?: Strength | null; onOpenCorrections?: () => void }) {
  const [open, setOpen] = useState(false);
  const [copied, setCopied] = useState(false);
  const hint = suggestClaude(lang, turn, strength);
  return (<>
    {hint && !open && (
      <div className="claudehint small" data-testid="claude-hint">{hint.line.replace(/Ask Claude\?$/, "")}<button className="link corrbtn" onClick={() => setOpen(true)} data-testid="claude-hint-btn"><b>{t(lang, "claude.ask")}?</b></button></div>
    )}
    <div className="row wrap small answeracts noprint">
      <button className="ghost mini" onClick={() => copyOrSelect(turn.answer, null).then(setCopied)} data-testid="answer-copy">{copied ? "✓ " + t(lang, "claude.copied") : t(lang, "claude.copy")}</button>
      <button className="ghost mini" onClick={() => setOpen(!open)} aria-expanded={open} data-testid="claude-ask">✦ {t(lang, "claude.ask")}</button>
    </div>
    {open && <ClaudeCard lang={lang} turn={turn} why={hint?.why ?? null} strength={strength} onClose={() => setOpen(false)} onOpenCorrections={onOpenCorrections} />}
  </>);
}

/** L-U1: "Correct this" under an answer → write the right answer → Save correction (on this laptop only). */
function CorrectThis({ lang, question, wrong, onOpen }: { lang: Lang; question: string; wrong: string; onOpen?: () => void }) {
  const [open, setOpen] = useState(false);
  const [right, setRight] = useState("");
  const [saved, setSaved] = useState(false);
  const [err, setErr] = useState("");
  const save = () => correctionAdd(question, wrong, right).then(() => { setSaved(true); setOpen(false); setErr(""); }).catch((e) => setErr(corrError(lang, String(e))));
  if (saved) return (
    <p className="small ok noprint" data-testid="corr-saved">{t(lang, "corr.saved")}{onOpen && <> <button className="link corrbtn" onClick={onOpen} data-testid="corr-open">{t(lang, "corr.open")}</button></>}</p>
  );
  if (!open) return <div className="noprint"><button className="link corrbtn small" onClick={() => setOpen(true)} data-testid="corr-this">✎ {t(lang, "corr.correct")}</button></div>;
  return (
    <div className="corrcard noprint" data-testid="corr-card">
      <b>{t(lang, "corr.what")}</b>
      <input dir="auto" value={right} maxLength={2000} autoFocus placeholder={t(lang, "corr.hint")} onChange={(e) => setRight(e.target.value)}
        onKeyDown={(e) => { if (e.key === "Enter" && right.trim()) save(); if (e.key === "Escape") setOpen(false); }} aria-label={t(lang, "corr.what")} data-testid="corr-input" />
      {err && <p className="warn small" data-testid="corr-card-err">⚠ {err}</p>}
      <div className="row wrap">
        <button className="gold" disabled={!right.trim()} onClick={save} data-testid="corr-save">{t(lang, "corr.save")}</button>
        <button className="ghost" onClick={() => { setOpen(false); setErr(""); }} data-testid="corr-cancel">{t(lang, "corr.cancel")}</button>
      </div>
    </div>
  );
}

function Chip({ lang, c, onRemove }: { lang: Lang; c: AttachView; onRemove?: () => void }) {
  return (
    <span className="chip filechip on" data-testid="attach-chip">
      {c.kind !== "folder" && <span className="chiptag" style={{ background: fileIcon(c.kind).color }}>{chipTag(c.kind)}</span>}
      <span dir="auto">{chipLine(lang, c)}</span>
      {onRemove && <button type="button" className="link" aria-label={t(lang, "attach.remove", { name: c.name })} onClick={onRemove} data-testid="attach-remove">×</button>}
    </span>
  );
}

export function ChatScreen({ lang, first, open, fresh, onOpenModels, onOpenCorrections, onSaved, onWorking, onOrder, onOpenLibrary, onOpenTranscriber, onOpenSkill }: {
  lang: Lang;
  /** SK-U3: the skill chip under an answer opens that skill's page. */
  onOpenSkill?: (name: string) => void;
  /** A message from another screen. LIB-U7: with `library`, a new chat that reads that library (asked from 📚 Libraries). */
  first?: { text: string; n: number; library?: string; hear?: string[] } | null;
  /** TR-U3: "Open in Transcriber" on a long recording. */
  onOpenTranscriber?: (id: string) => void;
  /** Open a saved chat (from the side list). n changes each time, so the same chat can be reopened. */
  open?: { id: string; n: number } | null;
  /** "+ New chat" pressed in the side list (a counter). */
  fresh?: number;
  onOpenModels: () => void;
  /** Settings → Internet (from the "add your key" card). */
  /** No longer used by the chat (the search needs no key now); kept so App.tsx stays unchanged. */
  onOpenSettings?: () => void;
  /** L-U2: "See all corrections" after Save correction. */
  onOpenCorrections?: () => void;
  /** A turn finished and was saved: the list refreshes and marks the open chat. */
  onSaved?: (current: string | null) => void;
  onWorking?: (busy: boolean) => void;
  /** U10: a clear order typed here ("open models") is carried out instead of asked (true = it was an order). */
  onOrder?: (text: string) => Promise<boolean>;
  /** LIB-U3 "Open in 📚 Libraries". */
  onOpenLibrary?: (lib: string, book?: number) => void;
}) {
  const [turns, setTurns] = useState<Turn[]>([]);
  const [openFailed, setOpenFailed] = useState(false);
  const [draft, setDraft] = useState("");
  // R2: Ali's tap on the depth row counts for the next question only (null = Auto: the model picks)
  const [depth, setDepth] = useState<Depth | null>(null);
  const [names, setNames] = useState<Record<string, string>>({});
  const [strength, setStrength] = useState<StrengthView | null>(null);
  // X-U3: the maths panel (null = closed), filled from a maths card or empty
  const [panel, setPanel] = useState<{ req: MathsReq; n: number } | null>(null);
  const openPanel = (req: MathsReq) => setPanel((p) => ({ req, n: (p?.n ?? 0) + 1 }));
  // DOC-U5 (U1–U6): chips waiting in the type box, recent files, the 📎 menu, the drop highlight
  const [chips, setChips] = useState<AttachView[]>([]);
  const [recent, setRecent] = useState<RecentView[]>([]);
  const [allRecent, setAllRecent] = useState(false);
  const [menu, setMenu] = useState(false);
  const [over, setOver] = useState(false);
  const [attachNote, setAttachNote] = useState("");
  const gotAttach = (o: { pending: AttachView[]; skipped: string[] }) => { setChips(o.pending); setAttachNote(o.skipped.length ? t(lang, "attach.skipped", { list: o.skipped.join(", ") }) : ""); };
  const pick = (folder: boolean) => {
    setMenu(false);
    attachPick(folder).then(gotAttach, (e) => setAttachNote(t(lang, "attach.pickFailed", { why: String(e) })));
  };
  // LIB-U1: Ali's 📚 pick for this chat (null = the AI picks), the picker in the box, the libraries
  const [libPick, setLibPick] = useState<string | null>(null);
  const [libMenu, setLibMenu] = useState(false);
  const [libs, setLibs] = useState<LibView[]>([]);
  const pickLibrary = (id: string | null) => { libraryChoose(id).then(() => setLibPick(id)).catch(() => {}); };
  // LIB-U3: the page beside the answer (which turn, its citations, which one)
  const [viewer, setViewer] = useState<{ turn: number; lib: string; list: CiteView[]; at: number } | null>(null);
  const openCite = (i: number, c: CiteView) => {
    const cs = turns[i]?.citations;
    if (!cs) return;
    const v = viewerAt(cs, c);
    setViewer({ turn: i, lib: cs.library, list: v.list, at: v.at });
  };
  // LIB-U11: "add these to my crane manuals" with files → asked first; nothing happens before Add
  const [addAsk, setAddAsk] = useState<{ lib: { id: string; name: string }; books: number; pages: number; busy?: boolean; other?: boolean } | null>(null);
  const [addNote, setAddNote] = useState("");
  const end = useRef<HTMLDivElement>(null);
  const sentFirst = useRef(0);
  const onSavedRef = useRef(onSaved);
  onSavedRef.current = onSaved;

  useEffect(() => {
    getView().then((v) => setNames(Object.fromEntries(v.items.map((x) => [x.id, x.name])))).catch(() => {});
    // S-U2: the latest real strength test (none = no "weak" suggestion; the example numbers are never used)
    strengthView().then(setStrength).catch(() => {});
    let off: (() => void) | undefined;
    let alive = true;
    onChat((e) => {
      setTurns((ts) => (ts.length ? [...ts.slice(0, -1), apply(ts[ts.length - 1], e)] : ts));
      if (e.kind === "done") { currentChat().then((id) => onSavedRef.current?.(id)).catch(() => {}); attachRecent().then(setRecent).catch(() => {}); }
    }).then((f) => { if (alive) off = f; else f(); });
    // the phone continued the chat on screen: its turns show here too (not while this side is answering)
    let offP: (() => void) | undefined;
    onChatsChanged((id) => {
      if (workingRef.current) return;
      currentChat().then((cur) => { if (cur === id) return openChat(id).then((c) => setTurns(c.turns.map(fromSaved))); }).catch(() => {});
    }).then((f) => { if (alive) offP = f; else f(); });
    let offA: (() => void) | undefined;
    let offD: (() => void) | undefined;
    attachPending().then(setChips).catch(() => {});
    libraryChoice().then(setLibPick).catch(() => {});
    libraryList().then(setLibs).catch(() => {});
    attachRecent().then(setRecent).catch(() => {});
    onAttach((o) => { gotAttach(o); setOver(false); }).then((f) => { if (alive) offA = f; else f(); });
    onDragOver(setOver).then((f) => { if (alive) offD = f; else f(); });
    return () => { alive = false; off?.(); offP?.(); offA?.(); offD?.(); };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => { end.current?.scrollIntoView?.({ block: "end" }); }, [turns]);

  const last = turns[turns.length - 1];
  const working = busy(last);
  const workingRef = useRef(working);
  workingRef.current = working;
  useEffect(() => { onWorking?.(working); }, [working, onWorking]);

  // Open a saved chat: its turns come back exactly as they were.
  const opened = useRef(0);
  useEffect(() => {
    if (!open || open.n === opened.current || working) return;
    opened.current = open.n;
    openChat(open.id).then((c) => { setOpenFailed(false); setTurns(c.turns.map(fromSaved)); setLibPick(null); setViewer(null); onSavedRef.current?.(c.id); })
      .catch(() => setOpenFailed(true));
  });

  // + New chat: the old chat stays saved; the next message starts a new one.
  const freshSeen = useRef(fresh ?? 0);
  useEffect(() => {
    if ((fresh ?? 0) === freshSeen.current || working) return;
    freshSeen.current = fresh ?? 0;
    clearChat().catch(() => {});
    setTurns([]);
    setLibPick(null);
    setViewer(null);
    setOpenFailed(false);
    onSavedRef.current?.(null);
  });

  const send = (text: string) => {
    if (!text.trim() || working) return;
    // LIB-U11: files in the box + "add these to my <library>" → asked first (Add / Another library… / Cancel)
    const named = chips.length ? libraryOrder(text, libs) : null;
    if (named) {
      const b = booksIn(chips);
      setAddNote("");
      setAddAsk({ lib: named, books: b.books, pages: b.pages });
      return;
    }
    // an order (only when nothing is attached): carried out by the Organizer, not sent to the model
    if (onOrder && !chips.length) {
      setDraft("");
      onOrder(text).catch(() => false).then((done) => { if (!done) ask(text); });
      return;
    }
    ask(text);
  };
  // noFiles (LIB-U7): a question asked from 📚 Libraries never takes the files waiting in this box; they stay here.
  // hear (TR-U3): recordings already written out, asked about again (the question comes back by itself)
  const ask = (text: string, noFiles = false, hear?: string[]) => {
    const files = noFiles ? [] : chips;
    setTurns((ts) => [...ts, newTurn(text, depth ?? undefined, files)]);
    if (!noFiles) setDraft("");
    const opts: SendOpts = { ...(depth ? { depth } : {}), ...(files.length ? { attach: true } : {}), ...(hear?.length ? { hear } : {}) };
    if (!noFiles) { setChips([]); setAttachNote(""); }
    setMenu(false);
    setDepth(null);
    sendChat(text, undefined, opts).catch(() => setTurns((ts) => [...ts.slice(0, -1), apply(ts[ts.length - 1], { kind: "error", code: "engine", detail: "" })]));
  };

  // Ali answered the web card: the same message runs again with his choice (one turn on screen).
  // "Search again now" (R6) does the same with the lines already searched, skipping the saved copies.
  const choose = (i: number, choice: WebChoice, opts: SendOpts = {}) => {
    if (working || i !== turns.length - 1) return;
    const { user: text, depthPick, files } = turns[i]; // Ali's words exactly, his depth pick and his files
    setTurns((ts) => [...ts.slice(0, i), newTurn(text, depthPick, files)]);
    sendChat(text, choice, resendOpts(turns[i], opts)).catch(() => setTurns((ts) => [...ts.slice(0, -1), apply(ts[ts.length - 1], { kind: "error", code: "engine", detail: "" })]));
  };
  // Ali tapped a money button ("Change" or a choice): the same words again, with his pick (one turn on screen)
  const pickMoney = (i: number, fix: MoneyFix) => {
    if (working || i !== turns.length - 1) return;
    const { user: text, files } = turns[i];
    setTurns((ts) => [...ts.slice(0, i), newTurn(text, undefined, files)]);
    sendChat(text, undefined, { money: fix }).catch(() => setTurns((ts) => [...ts.slice(0, -1), apply(ts[ts.length - 1], { kind: "error", code: "engine", detail: "" })]));
  };
  // SK-U3 "Not this skill": the same words again as a new turn, answered without these skills (that question only)
  const notThisSkill = (i: number, names: string[]) => {
    if (working || i !== turns.length - 1) return;
    const { user: text, files } = turns[i];
    setTurns((ts) => [...ts, newTurn(text, undefined, files)]);
    skipSkillsOnce(names).catch(() => {}).then(() => sendChat(text, undefined, {})).catch(() => setTurns((ts) => [...ts.slice(0, -1), apply(ts[ts.length - 1], { kind: "error", code: "engine", detail: "" })]));
  };
  // R-U3: the same question again, as a new turn, with the big brain for this one question only
  const brainAgain = (i: number) => {
    const model = offerBrain(turns[i]);
    if (working || !model) return;
    const { user: text, files } = turns[i];
    setTurns((ts) => [...ts, newTurn(text, undefined, files)]);
    sendChat(text, undefined, { model }).catch(() => setTurns((ts) => [...ts.slice(0, -1), apply(ts[ts.length - 1], { kind: "error", code: "engine", detail: "" })]));
  };
  const nowS = Math.floor(Date.now() / 1000);

  // A message typed in the box on another screen arrives here (each one once). LIB-U7: asked from 📚 Libraries →
  // a new chat that reads that library (its answer shows on the Libraries screen and is saved here as a chat).
  useEffect(() => {
    if (!first || first.n === sentFirst.current || working) return;
    sentFirst.current = first.n;
    if (first.hear?.length) { ask(first.text, true, first.hear); return; }
    if (!first.library) { send(first.text); return; }
    const { text, library } = first;
    setTurns([]);
    setViewer(null);
    onSavedRef.current?.(null);
    clearChat().catch(() => {}).then(() => libraryChoose(library)).then(() => { setLibPick(library); ask(text, true); }, () => ask(text, true));
  });
  // LIB-U11: Add → the chips go into the library (Rust takes them); the card says what was added
  const doAdd = (lib: { id: string; name: string }) => {
    setAddAsk((a) => (a ? { ...a, busy: true } : a));
    libraryAddChips(lib.id).then((o) => {
      setChips([]);
      setAddAsk(null);
      setDraft("");
      setAddNote(o.added.length ? t(lang, "lib.addDone", { lib: lib.name, list: o.added.map((a) => a.title).join(", ") }) : t(lang, "lib.addedNone", { lib: lib.name }));
      libraryList().then(setLibs).catch(() => {});
    }, (e) => { setAddAsk(null); setAddNote(t(lang, "lib.err.other", { why: String(e) })); });
  };

  return (
    <div className={"chat" + (over ? " dropping" : "")} data-testid="chat-screen"
      onDragEnter={(e) => { if (e.dataTransfer?.types?.includes("Files")) setOver(true); }}
      onDragOver={(e) => { if (over) e.preventDefault(); }}
      onDragLeave={(e) => { if (e.currentTarget === e.target) setOver(false); }}
      onDrop={(e) => { e.preventDefault(); setOver(false); }}>
      {over && (
        <div className="dropzone" data-testid="drop-zone" onDragLeave={() => setOver(false)}>
          <b>{t(lang, "attach.dropTitle")}</b>
          <span className="small mute">{t(lang, "attach.dropSub")}</span>
        </div>
      )}
      <h1>{t(lang, "chat.title")}</h1>
      {openFailed && <p className="warn small">{t(lang, "chat.openFailed")}</p>}
      <div className={viewer ? "chatsplit" : "chatone"}>
      <div className="turns">
        <WaitingActions lang={lang} />
        {turns.length === 0 && <MorningCard lang={lang} />}
        {turns.length === 0 && <p className="mute center">{t(lang, "chat.empty")}</p>}
        {turns.map((tn, i) => (
          <div key={i} className={"turn" + (isReport(tn) && tn.done ? " report" : "")}>
            <div className="you" dir="auto">
              {tn.files && tn.files.length > 0 && <div className="chips sentchips" data-testid="turn-files">{tn.files.map((c) => <Chip key={c.id + c.name} lang={lang} c={c} />)}</div>}
              {tn.user}
            </div>
            <div className="ans">
              <HeardBits lang={lang} turn={tn} onOpen={onOpenTranscriber} />
              {tn.loading && !tn.think && <p className="mute small">{loadingLine(lang, tn, names)}</p>}
              {routeLine(lang, tn, names) && <p className="mute small routeline" dir="auto" data-testid="chat-route">{routeLine(lang, tn, names)}</p>}
              {tn.think && (() => {
                // T2: step 1 (the big brain works it out, its work below), then step 2 (Jais writes)
                const [one, two] = twoStepLines(lang, tn, names)!;
                return (<>
                  <p className="mute small routeline" dir="auto" data-testid="chat-step1">{one}</p>
                  {tn.think.text && <details open className="small workbox" data-testid="chat-work"><summary className="mute">{t(lang, "chat.work")}</summary><p dir="auto" className="pre">{workText(tn.think.text)}</p></details>}
                  {tn.loading && <p className="mute small">{loadingLine(lang, tn, names)}</p>}
                  {two && <p className="mute small routeline" dir="auto" data-testid="chat-step2">{two}</p>}
                </>);
              })()}
              {!tn.loading && busy(tn) && !tn.hearing && !tn.answer && !tn.think?.text && !tn.codeAsk && !(tn.web && !tn.web.sources && !tn.web.failed) && <p className="mute small">{t(lang, "chat.thinking")}</p>}
              {tn.understood && tn.understood.text && (
                <p className="small understood" dir="auto" data-testid="understood">💡 {t(lang, "web.understood")} {tn.understood.text}{tn.understood.deep && <span className="mute"> · {t(lang, "web.deep")}</span>}</p>
              )}
              {tn.asstAsk && busy(tn) && !tn.using && <WhichAssistant key={tn.asstAsk.id} lang={lang} ask={tn.asstAsk} />}
              {tn.using && <UsingLine lang={lang} chip={tn.using} live={i === turns.length - 1 && !working} />}
              {tn.library && <LibUsingLine lang={lang} name={tn.library.name} live={i === turns.length - 1 && !working} current={libPick} onPick={pickLibrary} />}
              {(() => {
                // SK-U3 (like Claude) for every answer (Ali, 2026-12-10): the steps as they happen in an open box; once
                // the answer is done it folds into "✓ N steps". Results (maths, files, sources) and failed steps stay out.
                const tools = tn.tools ?? [];
                const f = foldSteps(tn.skills, tools, busy(tn));
                const line = (j: number) => <ToolLine key={j} lang={lang} note={tools[j].note} done={tools[j].done} onMaths={openPanel} />;
                const sl = (list: number[]) => list.length > 0 ? <ul className="steps small skillsteps" data-testid="skill-steps">{list.map((j) => <li key={j} dir={lang === "ar" ? "rtl" : "ltr"}>{skillStepLine(lang, tn.skills![j])}</li>)}</ul> : null;
                const skillLines = sl(f.skillsFolded);
                const folded = f.folded.length > 0 ? <ul className="steps small toolsteps" data-testid="tool-steps">{f.folded.map(line)}</ul> : null;
                const shown = f.shown.length > 0 ? <ul className="steps small toolsteps" data-testid="tool-results">{f.shown.map(line)}</ul> : null;
                return (<>
                  {f.box && (
                    <details className="small stepsbox" open={busy(tn)} data-testid="steps-box">
                      <summary className="mute">{stepsSummary(lang, f.n, !busy(tn))}</summary>
                      {skillLines}{folded}
                    </details>
                  )}
                  {sl(f.skillsShown)}{shown}
                </>);
              })()}
              {tn.codeAsk && busy(tn) && <CodeAskCard key={tn.codeAsk.id} lang={lang} ask={tn.codeAsk} onOtherFiles={() => pick(false)} />}
              {tn.looksAsk && busy(tn) && <LooksCard key={tn.looksAsk.id} lang={lang} ask={tn.looksAsk} />}
              {tn.checking && !tn.toolCheck && !tn.codeAsk && busy(tn) && <p className="mute small" data-testid="tool-checking">{t(lang, "tools.checking")}</p>}
              {tn.webAsk && (() => {
                const a = tn.webAsk;
                const live = i === turns.length - 1 && !working;
                const Lines = ({ list }: { list: string[] }) => <ul className="lines">{list.map((q, k) => <li key={k}><span className="sent" dir="auto">{q}</span></li>)}</ul>;
                if (a.reason === "deep_plan" && !a.private.length) return (
                  <PlanCard key={a.queries.join("|")} lang={lang} queries={a.queries} live={live}
                    onStart={(lines) => choose(i, { kind: "search", queries: lines })} onNo={() => choose(i, { kind: "no_web" })} />
                );
                if (a.private.length) return (
                  <div className="webcard lock" data-testid="web-private">
                    <b>🔒 {privateLine(lang, a.private)}</b>
                    {a.clean.length ? (<>
                      <div className="mute small">{t(lang, "web.withoutQ")}</div>
                      <Lines list={a.clean} />
                    </>) : <div className="mute small">{t(lang, "web.nothingLeft")}</div>}
                    <div className="row wrap">
                      {a.clean.length > 0 && <button className="gold" disabled={!live} onClick={() => choose(i, { kind: "search", queries: a.clean })} data-testid="web-search-clean">{t(lang, "web.searchThis")}</button>}
                      <button className="ghost" disabled={!live} onClick={() => choose(i, { kind: "no_web" })} data-testid="web-no">{t(lang, "web.dontSearch")}</button>
                    </div>
                  </div>
                );
                return (
                  <div className="webcard" data-testid="web-ask">
                    <b>🌐 {t(lang, "web.needs")}</b>
                    <div className="small">{webWhy(lang, a.reason)}</div>
                    <div className="mute small">{t(lang, "web.onlyThese")}</div>
                    <Lines list={a.queries} />
                    <div className="row wrap">
                      <button className="gold" disabled={!live} onClick={() => choose(i, { kind: "search", queries: a.queries })} data-testid="web-search">{t(lang, "web.search")}</button>
                      <button className="ghost" disabled={!live} onClick={() => choose(i, { kind: "no_web" })} data-testid="web-no">{t(lang, "web.noWeb")}</button>
                    </div>
                  </div>
                );
              })()}
              {tn.web && !tn.web.sources && !tn.web.failed && busy(tn) && (
                <div className="webcard" data-testid="web-searching">
                  <div className="row wrap"><b>🌐 {searchingTitle(lang, tn.web)}</b><button className="ghost" onClick={() => stopChat()}>{t(lang, "chat.stop")}</button></div>
                  <ul className="steps" aria-live="polite">{shownSteps(lang, tn.web.steps).map((line, j) => <li key={j} dir={lang === "ar" ? "rtl" : "ltr"}>✓ {line}</li>)}</ul>
                </div>
              )}
              {tn.web?.sources && shownSteps(lang, tn.web.steps).length > 0 && (
                <details className="small"><summary className="mute">{t(lang, "web.stepsDone", { n: localDigits(lang, String(shownSteps(lang, tn.web.steps).length)) })}</summary>
                  <ul className="steps">{shownSteps(lang, tn.web.steps).map((line, j) => <li key={j} dir={lang === "ar" ? "rtl" : "ltr"}>{line}</li>)}</ul>
                </details>
              )}
              {tn.web?.failed && <p className="warn small" data-testid="web-failed">⚠ {webFailedLine(lang, tn.web.failed)}</p>}
              {tn.thinking && <details className="small"><summary className="mute">{t(lang, "chat.showThinking")}</summary><p dir="auto" className="pre mute">{tn.thinking}</p></details>}
              {isReport(tn) && tn.done && (
                <div className="rephead" data-testid="report-head"><b>📄 {t(lang, "web.rep.title")}</b><div className="mute small">{reportStats(lang, tn)}</div></div>
              )}
              {tn.money && <MoneyBox lang={lang} c={tn.money} live={i === turns.length - 1 && !working} onPick={(f) => pickMoney(i, f)} />}
              {tn.date && <DateBox lang={lang} c={tn.date} live={i === turns.length - 1 && !working} onWeb={() => choose(i, { kind: "search", queries: [HIJRI_QUERY] })} />}
              {tn.moneyAsk && <MoneyAskBox lang={lang} a={tn.moneyAsk} live={i === turns.length - 1 && !working} onPick={(f) => pickMoney(i, f)} />}
              {tn.answer && !moneyHidesAnswer(tn) && (tn.library || tn.citations
                ? <CitedAnswer lang={lang} text={shownAnswer(lang, tn)} citations={tn.citations} live={busy(tn)} onOpen={(c) => openCite(i, c)} />
                : <Markdown className={tn.why?.startsWith("tool") ? "result" : undefined} text={tn.made ? withoutSkillBlock(shownAnswer(lang, tn)) : shownAnswer(lang, tn)} caret={busy(tn) ? <span className="caret" /> : null} />)}
              {tn.citations && tn.done && <LibNotes lang={lang} citations={tn.citations} onOpen={(c) => openCite(i, c)} />}
              {tn.citations && tn.done && !tn.citations.books && !tn.citations.error && i === turns.length - 1 && (
                <div className="row wrap small noprint">
                  <button type="button" className="ghost" disabled={working} onClick={() => ask(t(lang, "lib.everythingMsg", { q: tn.user }))} data-testid="lib-everything">{t(lang, "lib.everything")}</button>
                </div>
              )}
              {writerLine(lang, tn) && <p className={"small " + (tn.writer === "fixed" ? "mute" : "warn")} data-testid="chat-writer">{tn.writer === "fixed" ? "✓ " : "⚠ "}{writerLine(lang, tn)}</p>}
              {tn.made && tn.done && <MadeSkill lang={lang} made={tn.made} />}
              {tn.done && (usedSkills(tn.skills).length > 0 || skippedSkills(tn.skills).length > 0) && (
                <SkillChips lang={lang} turn={tn} live={i === turns.length - 1 && !working} onOpen={onOpenSkill} onNotThis={(names) => notThisSkill(i, names)} />
              )}
              {tn.toolCheck && tn.done && toolCheckLine(lang, tn.toolCheck) && <p className={"small " + (checkWarns(tn.toolCheck) ? "warn" : "ok")} dir={lang === "ar" ? "rtl" : "ltr"} data-testid="tool-check">{toolCheckLine(lang, tn.toolCheck)}</p>}
              {tn.web?.checked && tn.web.checked.length > 0 && tn.done && (() => {
                const c = checkedLines(lang, tn.web.checked);
                return (<div className="small" data-testid="web-checked">
                  {c.ok && <p className="ok">✓ {c.ok}</p>}
                  {c.unsure && <p className="warn">⚠ {c.unsure}</p>}
                  {marksKey(lang, tn.web.checked) && <p className="mute">{marksKey(lang, tn.web.checked)}</p>}
                </div>);
              })()}
              {tn.done && (citeWarnings(lang, tn.web?.cites).length > 0 || copyLines(lang, tn.web?.copies, tn.web?.sources?.length ?? 0).length > 0) && (
                <div className="small" data-testid="web-warnings">
                  {citeWarnings(lang, tn.web?.cites).length > 0 && <>
                    <b className="warn">⚠ {t(lang, "web.warnTitle")}</b>
                    <ul className="warnlist">{citeWarnings(lang, tn.web?.cites).map((w, k) => <li key={k} dir={lang === "ar" ? "rtl" : "ltr"}>{w}</li>)}</ul>
                  </>}
                  {copyLines(lang, tn.web?.copies, tn.web?.sources?.length ?? 0).map((w, k) => <p key={k} className="mute">{w}</p>)}
                </div>
              )}
              {tn.web?.sources && tn.web.sources.length > 0 && <Sources lang={lang} list={tn.web.sources} at={tn.web.at} copies={tn.web.copies} />}
              {isReport(tn) && tn.done && (
                <div className="row wrap small noprint">
                  <button className="ghost" onClick={(e) => printReport((e.currentTarget as HTMLElement).closest(".turn"))} data-testid="report-pdf">📄 {t(lang, "web.rep.pdf")}</button>
                  <span className="mute">{t(lang, "web.rep.pdfHint")}</span>
                </div>
              )}
              {tn.web && tn.done && savedLine(lang, tn.web.saved, nowS) && (
                <div className="row wrap small" data-testid="web-saved">
                  <span className={"tag " + (tn.web.saved?.stale ? "t-warn" : "t-dl")}>💾 {savedLine(lang, tn.web.saved, nowS)}</span>
                  {(tn.web.saved?.from_saved ?? 0) > 0 && tn.web.query && (
                    <button className="ghost" disabled={working || i !== turns.length - 1} data-testid="web-again"
                      onClick={() => choose(i, { kind: "search", queries: tn.web!.query.split(" · ").filter(Boolean) }, { refresh: true })}>↻ {t(lang, "web.again")}</button>
                  )}
                  {(tn.web.saved?.from_saved ?? 0) > 0 && tn.web.saved?.fetched === 0 && <span className="mute">{t(lang, "web.fromSaved")}</span>}
                </div>
              )}
              {tn.ask && <p className="warn">{askLine(lang, tn.ask.code, tn.ask.detail)}</p>}
              {tn.error && (
                <p className="warn small">{errorLine(lang, tn.error.code)}{" "}
                  {["nothing_downloaded", "nothing_fits", "manual_too_big"].includes(tn.error.code) && <button className="ghost" onClick={onOpenModels}>{t(lang, "chat.openModels")}</button>}
                  {["speech_model", "heard_failed"].includes(tn.error.code) && onOpenTranscriber && <button className="ghost" onClick={() => onOpenTranscriber("")} data-testid="chat-open-transcriber">{t(lang, "tr.chat.open")}</button>}
                </p>
              )}
              {tn.done && usedLines(lang, tn.corrections).length > 0 && (
                <div className="corrline small" data-testid="corr-used">
                  {usedLines(lang, tn.corrections).map((l, k) => <span key={k} className="chip corr">{l}</span>)}
                  {tn.toolCheck?.verdict === "ok" && <span className="chip ok">{t(lang, "corr.checkedByCode")}</span>}
                </div>
              )}
              <p className="mute small" data-testid="chat-meta">{metaLine(lang, tn, names)}</p>
              {offerBrain(tn) && (
                <p className="small noprint">
                  <button className="link" disabled={working} title={t(lang, "route.brainHint", { model: names[offerBrain(tn)!] ?? offerBrain(tn)! })}
                    onClick={() => brainAgain(i)} data-testid="chat-brain">{t(lang, "route.brain")}</button>
                </p>
              )}
              {tn.done && tn.answer.trim() && <AnswerActions key={"q" + i + tn.user} lang={lang} turn={tn} strength={strengthFor(lang, strength, tn.user, tn.job)} onOpenCorrections={onOpenCorrections} />}
              {tn.done && tn.answer.trim() && tn.done.finish !== "stopped_by_you" && <CorrectThis key={tn.user + i} lang={lang} question={tn.user} wrong={shownAnswer(lang, tn)} onOpen={onOpenCorrections} />}
            </div>
          </div>
        ))}
        <div ref={end} />
      </div>
      {viewer && (
        <PageViewer lang={lang} lib={viewer.lib} list={viewer.list} at={viewer.at} onAt={(at) => setViewer((v) => (v ? { ...v, at } : v))}
          onClose={() => setViewer(null)} onOpenLib={onOpenLibrary ? (book) => onOpenLibrary(viewer.lib, book) : undefined} />
      )}
      </div>
      <div className="composewrap">
      <div className="depthrow row wrap small" role="group" aria-label={t(lang, "depth.label")} data-testid="depth-row">
        <span className="mute">{t(lang, "depth.label")}</span>
        {DEPTHS.map((d) => (
          <button key={d.key} type="button" className={"chip" + (depth === d.code ? " on" : "")} aria-pressed={depth === d.code}
            title={t(lang, "depth.help")} onClick={() => setDepth(d.code)} data-testid={"depth-" + (d.code ?? "auto")}>{d.icon} {t(lang, d.key)}</button>
        ))}
      </div>
      {(() => {
        const shown = recent.filter((r) => !chips.some((c) => c.name === r.name));
        if (!shown.length) return null;
        const list = allRecent ? shown : shown.slice(0, 4);
        return (
          <div className="row wrap small recentrow" data-testid="recent-row">
            <span className="mute">{t(lang, "attach.recent")}</span>
            {list.map((r) => (
              <button key={r.name} type="button" className="chip filechip" onClick={() => attachAddRecent(r.name).then(setChips).catch(() => {})} data-testid="recent-file">
                <span className="chiptag" style={{ background: fileIcon(r.kind).color }}>{chipTag(r.kind)}</span> <span dir="auto">{r.name}</span>
              </button>
            ))}
            {shown.length > 4 && <button type="button" className="link" onClick={() => setAllRecent(!allRecent)} data-testid="recent-more">{t(lang, allRecent ? "attach.lessRecent" : "attach.moreRecent")}</button>}
          </div>
        );
      })()}
      {chips.length > 0 && (
        <div className="chips" data-testid="attach-chips">
          {chips.map((c) => <Chip key={c.id} lang={lang} c={c} onRemove={() => attachRemove(c.id).then(setChips).catch(() => {})} />)}
        </div>
      )}
      {attachNote && <p className="small coral" dir="auto" data-testid="attach-note">{attachNote}</p>}
      {addAsk && (
        <div className="clipwrap" style={{ display: "block" }}>
          <AddAskCard lang={lang} lib={addAsk.lib.name} books={addAsk.books} pages={addAsk.pages} busy={addAsk.busy}
            onAdd={() => doAdd(addAsk.lib)} onOther={() => setAddAsk({ ...addAsk, other: !addAsk.other })} onCancel={() => setAddAsk(null)} />
          {addAsk.other && <LibraryPicker lang={lang} current={addAsk.lib.id} onClose={() => setAddAsk((a) => (a ? { ...a, other: false } : a))}
            onPick={(id) => { const l = libs.find((x) => x.id === id); if (l) setAddAsk((a) => (a ? { ...a, lib: { id: l.id, name: l.name }, other: false } : a)); }} />}
        </div>
      )}
      {addNote && <p className="small libcheck" dir="auto" data-testid="lib-add-note">{addNote}</p>}
      {libPick && libs.some((l) => l.id === libPick) && (
        <div className="chips" data-testid="lib-chosen">
          <span className="chip filechip">{t(lang, "lib.chosen", { name: "⁨" + libs.find((l) => l.id === libPick)!.name + "⁩" })}
            <button type="button" className="link" aria-label={t(lang, "lib.pickAuto")} onClick={() => pickLibrary(null)} data-testid="lib-chosen-x"> ✕</button></span>
        </div>
      )}
      <form className="composer" onSubmit={(e) => { e.preventDefault(); send(draft); }}>
        <div className="clipwrap">
          <button type="button" className="ghost" title={t(lang, "attach.menu")} aria-label={t(lang, "attach.menu")} aria-expanded={menu} onClick={() => setMenu(!menu)} data-testid="attach-btn">📎</button>
          {menu && (
            <div className="clipmenu" role="menu" data-testid="attach-menu">
              <button type="button" role="menuitem" onClick={() => pick(false)} data-testid="attach-files">📄 {t(lang, "attach.files")}</button>
              <button type="button" role="menuitem" onClick={() => pick(true)} data-testid="attach-folder">📁 {t(lang, "attach.folder")}</button>
              <details className="small" data-testid="attach-types">
                <summary>{t(lang, "attach.types")}</summary>
                <ul className="lines">{typeLines(lang).map((l) => <li key={l} dir="auto">{l}</li>)}</ul>
              </details>
            </div>
          )}
        </div>
        <textarea dir="auto" rows={2} value={draft} placeholder={t(lang, "attach.placeholder")} aria-label={t(lang, "chat.placeholder")}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => { if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) { e.preventDefault(); send(draft); } }} data-testid="chat-input" />
        <div className="clipwrap">
          <button type="button" className={"ghost" + (libPick ? " on" : "")} title={t(lang, "lib.button")} aria-label={t(lang, "lib.button")} aria-expanded={libMenu}
            onClick={() => { setLibMenu(!libMenu); libraryList().then(setLibs).catch(() => {}); }} data-testid="lib-btn">📚</button>
          {libMenu && <LibraryPicker lang={lang} current={libPick} onPick={pickLibrary} onClose={() => setLibMenu(false)} />}
        </div>
        <button type="button" className="ghost" title={t(lang, "maths.open")} aria-label={t(lang, "maths.open")} onClick={() => openPanel({ op: "solve" })} data-testid="maths-panel-btn">🧮</button>
        {working
          ? <button type="button" className="ghost" onClick={() => stopChat()} data-testid="chat-stop">{t(lang, "chat.stop")}</button>
          : <button type="submit" className="gold" disabled={!draft.trim()} data-testid="chat-send">{t(lang, "chat.send")}</button>}
      </form>
      </div>
      {panel && <MathsPanel key={panel.n} lang={lang} start={panel.req} onClose={() => setPanel(null)} onToChat={(text) => { setDraft(text); setPanel(null); }} />}
    </div>
  );
}
