// Learn (Ali's OK LN-U1–U6, mockups/studio_learn_auto_combined.html): Lessons (a path like language apps, LN-U2),
// My cards (a mymind-like grid with tags and search, save anything, LN-U1/U4), Practice (FSRS: flip, then Again ·
// Hard · Good · Easy with what each does, LN-U3), and the streak + today's count (LN-U5). Turkish first (LN-U6).
// Everything exact (checks, grading, dates, streak) is decided by learn_app.py; this screen shows it.
import { useEffect, useMemo, useState } from "react";
import { t, type Lang } from "./i18n";
import {
  cardMessages, firstJson, learnAdd, learnAnswer, learnAsk, learnCheck, learnFinish, learnGrade, learnLesson, learnNext, learnReadPhoto,
  learnSaveLesson, learnUndo, learnView, lessonMessages, wait, type CardView, type Exercise, type Grade, type Lesson, type NextCard, type Rating, type View,
} from "./learn";

const DECK = "Turkish";
const RATINGS: Rating[] = ["again", "hard", "good", "easy"];

/** Say a word with the laptop's own voice (Windows' Turkish voice if it is installed). */
function speak(text: string, lang = "tr-TR"): boolean {
  try {
    const s = window.speechSynthesis; if (!s) return false;
    const u = new SpeechSynthesisUtterance(text); u.lang = lang; u.rate = 0.9;
    const v = s.getVoices().find((x) => x.lang.toLowerCase().startsWith(lang.slice(0, 2))); if (v) u.voice = v;
    s.cancel(); s.speak(u); return !!v || s.getVoices().length === 0;
  } catch { return false; }
}

function Exercise({ e, lang, onDone }: { e: Exercise; lang: Lang; onDone: (g: Grade) => void }) {
  const [given, setGiven] = useState<string>("");
  const [order, setOrder] = useState<number[]>([]);
  const [left, setLeft] = useState<number | null>(null);
  const [pairs, setPairs] = useState<[number, number][]>([]);
  const [grade, setGrade] = useState<Grade | null>(null);
  const rights = useMemo(() => (e.type === "match" ? e.pairs.map((_, i) => i).sort((a, b) => (e.pairs[a][1] < e.pairs[b][1] ? -1 : 1)) : []), [e]);
  const check = async (g: unknown) => { const r = await learnGrade(e, g); setGrade(r.grade); };
  const answerText = e.type === "match" ? "" : e.answer;
  return (
    <div className="ln-ex" data-testid="ln-ex">
      <p className="small mute">{t(lang, `ln.ex.${e.type}` as const)}</p>
      {e.type !== "match" && <p className="ln-q" dir="auto">{e.q}</p>}
      {e.type === "pick" && <div className="ln-opts">{e.options.map((o) => <button key={o} className={"ln-opt" + (given === o ? " on" : "")} disabled={!!grade} onClick={() => setGiven(o)} dir="auto">{o}</button>)}</div>}
      {e.type === "order" && (
        <>
          <div className="ln-line" data-testid="ln-line" dir="auto">{order.map((i, k) => <button key={k} className="ln-tok on" disabled={!!grade} onClick={() => setOrder(order.filter((_, j) => j !== k))}>{e.tokens[i]}</button>)}</div>
          <div className="ln-opts">{e.tokens.map((tk, i) => !order.includes(i) && <button key={i} className="ln-tok" disabled={!!grade} onClick={() => setOrder([...order, i])} data-testid={"ln-tok-" + i}>{tk}</button>)}</div>
        </>
      )}
      {e.type === "type" && <input className="ln-type" value={given} disabled={!!grade} onChange={(x) => setGiven(x.target.value)} onKeyDown={(x) => { if (x.key === "Enter" && given.trim()) void check(given); }} dir="auto" lang="tr" autoFocus aria-label={t(lang, "ln.ex.type")} data-testid="ln-typein" />}
      {e.type === "match" && (
        <div className="ln-match">
          <div>{e.pairs.map(([a], i) => { const done = pairs.some((p) => p[0] === i); return <button key={i} className={"ln-opt" + (left === i ? " on" : "") + (done ? " done" : "")} disabled={done || !!grade} onClick={() => setLeft(i)} dir="auto" data-testid={"ln-l-" + i}>{a}</button>; })}</div>
          <div>{rights.map((j) => { const done = pairs.some((p) => p[1] === j); return <button key={j} className={"ln-opt" + (done ? " done" : "")} disabled={done || left === null || !!grade} onClick={() => { if (left === null) return; const np = [...pairs, [left, j] as [number, number]]; setPairs(np); setLeft(null); if (np.length === e.pairs.length) void check(np.map(([a, b]) => [e.pairs[a][0], e.pairs[b][1]])); }} dir="auto" data-testid={"ln-r-" + j}>{e.pairs[j][1]}</button>; })}</div>
        </div>
      )}
      {!grade && e.type !== "match" && (
        <button className="gold" disabled={e.type === "order" ? order.length === 0 : !given.trim()} onClick={() => void check(e.type === "order" ? order.map((i) => e.tokens[i]).join(" ") : given)} data-testid="ln-check">{t(lang, "ln.check")}</button>
      )}
      {grade && (
        <div className={"ln-fb " + grade} role="status" data-testid="ln-fb">
          <b>{t(lang, `ln.g.${grade}` as const)}</b>
          {grade !== "right" && answerText && <span dir="auto"> {t(lang, "ln.answerIs")} <b>{answerText}</b></span>}
          {grade === "wrong" && e.type === "match" && <span> {e.pairs.map(([a, b]) => `${a} = ${b}`).join(" · ")}</span>}
          <button className="gold" onClick={() => onDone(grade)} data-testid="ln-next">{t(lang, "ln.continue")}</button>
        </div>
      )}
    </div>
  );
}

function LessonPlayer({ lesson, lang, onClose }: { lesson: Lesson; lang: Lang; onClose: (finished: boolean) => void }) {
  const [step, setStep] = useState(0); // 0..4 words, then the exercises
  const [right, setRight] = useState(0);
  const [done, setDone] = useState<{ added: number } | null>(null);
  const [noVoice, setNoVoice] = useState(false);
  const total = lesson.words.length + lesson.exercises.length;
  const finish = async () => setDone(await learnFinish(DECK, lesson.id));
  const w = step < lesson.words.length ? lesson.words[step] : null;
  const e = !w && step - lesson.words.length < lesson.exercises.length ? lesson.exercises[step - lesson.words.length] : null;
  useEffect(() => { if (!w && !e && !done) void finish(); }, [step]); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <div className="ln-player card" data-testid="ln-player">
      <div className="row"><button className="ghost mini" onClick={() => onClose(!!done)} aria-label={t(lang, "ln.close")}>✕</button>
        <div className="st-bar grow" role="progressbar" aria-valuenow={Math.min(step, total)} aria-valuemax={total}><i style={{ width: `${(Math.min(step, total) / total) * 100}%` }} /></div></div>
      {w && (
        <div className="ln-word" data-testid="ln-word">
          <p className="small mute">{t(lang, "ln.newWord", { n: step + 1, of: lesson.words.length })}</p>
          <p className="ln-front" dir="auto" lang="tr">{w.front} <button className="ghost mini" onClick={() => setNoVoice(!speak(w.front))} aria-label={t(lang, "ln.say")} data-testid="ln-say">🔊</button></p>
          <p className="ln-back">{w.back}{w.ar && <span className="ar" dir="rtl"> · {w.ar}</span>}</p>
          <p className="ln-example" dir="auto" lang="tr">“{w.example}” <button className="ghost mini" onClick={() => setNoVoice(!speak(w.example))} aria-label={t(lang, "ln.say")}>🔊</button>{w.example_back && <span className="mute"><br />{w.example_back}</span>}</p>
          {noVoice && <p className="small mute">{t(lang, "ln.noVoice")}</p>}
          <button className="gold" onClick={() => setStep(step + 1)} data-testid="ln-gotit">{t(lang, "ln.gotIt")}</button>
        </div>
      )}
      {e && <Exercise key={step} e={e} lang={lang} onDone={(g) => { if (g !== "wrong") setRight(right + 1); setStep(step + 1); }} />}
      {!w && !e && (
        <div className="ln-done" data-testid="ln-done">
          <p className="ln-front">🎉 {t(lang, "ln.lessonDone")}</p>
          <p>{t(lang, "ln.score", { r: right, n: lesson.exercises.length })}</p>
          {done && <p className="small">{t(lang, "ln.wordsAdded", { n: done.added })}</p>}
          <button className="gold" onClick={() => onClose(true)} data-testid="ln-back">{t(lang, "ln.backToPath")}</button>
        </div>
      )}
    </div>
  );
}

function Practice({ lang, onChange }: { lang: Lang; onChange: () => void }) {
  const [card, setCard] = useState<NextCard | null | undefined>(undefined);
  const [flip, setFlip] = useState(false);
  const load = async () => { setFlip(false); setCard(await learnNext(DECK)); };
  useEffect(() => { void load(); }, []);
  const answer = async (r: Rating) => { if (!card) return; await learnAnswer(DECK, card.id, r); onChange(); await load(); };
  if (card === undefined) return <p className="mute small">…</p>;
  if (card === null) return <div className="ln-empty card" data-testid="ln-alldone"><p className="ln-front">✓ {t(lang, "ln.allDone")}</p><button className="ghost" onClick={async () => { await learnUndo(); onChange(); await load(); }} data-testid="ln-undo">↶ {t(lang, "ln.undo")}</button></div>;
  return (
    <div className="ln-practice" data-testid="ln-practice">
      <button className={"ln-flash" + (flip ? " flipped" : "")} onClick={() => setFlip(true)} data-testid="ln-flash" aria-label={t(lang, "ln.flip")}>
        <span className="ln-front" dir="auto" lang="tr">{card.front}</span>
        {flip ? <span className="ln-back" dir="auto">{card.back}{card.example && <small className="mute" dir="auto"><br />“{card.example}”</small>}</span> : <span className="small mute">{t(lang, "ln.flip")}</span>}
      </button>
      {flip && (
        <div className="ln-rates">
          {RATINGS.map((r) => <button key={r} className={"ln-rate " + r} onClick={() => void answer(r)} data-testid={"ln-rate-" + r}><b>{t(lang, `ln.r.${r}` as const)}</b><small>{wait(card.after[r])}</small></button>)}
        </div>
      )}
      <div className="row"><span className="small mute">{card.source}</span><span className="grow" /><button className="ghost mini" onClick={() => speak(card.front)} aria-label={t(lang, "ln.say")}>🔊</button>
        <button className="ghost mini" onClick={async () => { await learnUndo(); onChange(); await load(); }} data-testid="ln-undo">↶ {t(lang, "ln.undo")}</button></div>
    </div>
  );
}

function SaveAnything({ lang, onSaved }: { lang: Lang; onSaved: (msg: string) => void }) {
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [card, setCard] = useState<{ front: string; back: string; ar?: string; example?: string; tags?: string[] } | null>(null);
  const [problems, setProblems] = useState<string[]>([]);
  const [source, setSource] = useState("");
  const make = async (from: string, src: string) => {
    setBusy(true); setProblems([]); setCard(null); setSource(src);
    try {
      const c = firstJson(await learnAsk(cardMessages(DECK, from))) as typeof card;
      if (!c || typeof c.front !== "string" || typeof c.back !== "string") setProblems(["the_answer_was_not_a_card"]);
      else setCard({ ...c, back: c.back + (c.ar ? ` · ${c.ar}` : "") });
    } catch (e) { setProblems([String(e)]); } finally { setBusy(false); }
  };
  const save = async () => {
    if (!card) return;
    const r = await learnAdd(DECK, { front: card.front, back: card.back, example: card.example, tags: card.tags ?? [] }, source);
    if (r.problems.length) { setProblems(r.problems); return; }
    onSaved(t(lang, "ln.saved", { f: card.front })); setCard(null); setText("");
  };
  return (
    <div className="card ln-save" data-testid="ln-saveany">
      <b>{t(lang, "ln.saveTitle")}</b>
      <div className="st-say">
        <input value={text} onChange={(e) => setText(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter" && text.trim()) void make(text, ""); }} placeholder={t(lang, "ln.saveHint")} aria-label={t(lang, "ln.saveHint")} dir="auto" data-testid="ln-savetext" />
        <button className="gold" disabled={busy || !text.trim()} onClick={() => void make(text, "")} data-testid="ln-make">{t(lang, busy ? "ln.making" : "ln.make")}</button>
        <label className="ghost btnlike">📷 {t(lang, "ln.photo")}<input type="file" accept="image/*" hidden onChange={async (e) => { const f = e.target.files?.[0]; if (!f) return; try { const txt = await learnReadPhoto(f); setText(txt); await make(txt, t(lang, "ln.fromPhoto")); } catch (er) { setProblems([String(er) === "no_ocr_pack" ? t(lang, "ln.noOcr") : String(er)]); } }} data-testid="ln-photo" /></label>
      </div>
      {card && (
        <div className="ln-newcard" data-testid="ln-newcard">
          <label className="small">{t(lang, "ln.front")}<input value={card.front} onChange={(e) => setCard({ ...card, front: e.target.value })} dir="auto" /></label>
          <label className="small">{t(lang, "ln.back")}<input value={card.back} onChange={(e) => setCard({ ...card, back: e.target.value })} dir="auto" /></label>
          {card.example && <p className="small" dir="auto">“{card.example}”</p>}
          <div className="row wrap">{(card.tags ?? []).map((tg) => <span key={tg} className="chip">{tg}</span>)}<span className="grow" />
            <button className="gold" onClick={() => void save()} data-testid="ln-savecard">{t(lang, "ln.saveCard")}</button><button className="ghost" onClick={() => setCard(null)}>{t(lang, "ln.cancel")}</button></div>
        </div>
      )}
      {problems.length > 0 && <p className="small warn" role="alert" data-testid="ln-problems">{problems.map((p) => (p === "already_in_your_cards" ? t(lang, "ln.dup") : p)).join(" · ")}</p>}
    </div>
  );
}

export function LearnScreen({ lang }: { lang: Lang }) {
  const [tab, setTab] = useState<"lessons" | "cards" | "practice">("lessons");
  const [v, setV] = useState<View | null>(null);
  const [q, setQ] = useState("");
  const [open, setOpen] = useState<Lesson | null>(null);
  const [msg, setMsg] = useState("");
  const [writing, setWriting] = useState<string | null>(null);
  const load = async (query = q) => { try { setV(await learnView(DECK, query)); } catch (e) { setMsg(String(e)); } };
  useEffect(() => { void load(""); }, []); // eslint-disable-line react-hooks/exhaustive-deps
  const units = useMemo(() => { const m = new Map<string, View["lessons"]>(); for (const l of v?.lessons ?? []) m.set(l.unit, [...(m.get(l.unit) ?? []), l]); return [...m.entries()]; }, [v]);
  const nextId = v?.lessons.find((l) => !l.done)?.id;

  // LN-U2: the AI writes the unit's next lesson; the helper checks it; up to 3 tries with the exact problems
  const writeLesson = async (unit: string) => {
    setWriting(unit); setMsg("");
    const known = (v?.cards ?? []).map((c) => c.front);
    let last: { answer: string; problems: string[] } | undefined;
    try {
      for (let i = 0; i < 3; i++) {
        const answer = await learnAsk(lessonMessages(DECK, unit, known, last));
        const L = firstJson(answer) as Lesson | null;
        const p = L ? (await learnCheck({ ...L, unit })).problems : ["the_answer_was_not_a_lesson"];
        if (!p.length && L) { const s = await learnSaveLesson(DECK, { ...L, unit, id: L.id || `${unit}-${Date.now()}` }); if (s.saved) { setMsg(t(lang, "ln.lessonWritten", { t: L.title })); await load(); return; } last = { answer, problems: s.problems }; continue; }
        last = { answer, problems: p };
      }
      setMsg(t(lang, "ln.lessonFailed", { why: last?.problems.slice(0, 3).join("; ") ?? "" }));
    } catch (e) { setMsg(String(e)); } finally { setWriting(null); }
  };

  if (open) return <div className="learn"><LessonPlayer lesson={open} lang={lang} onClose={() => { setOpen(null); void load(); }} /></div>;
  return (
    <div className="learn" data-testid="learn">
      <div className="row wrap ln-head">
        <h1>{t(lang, "ln.title")}</h1><span className="chip">{DECK}</span><span className="grow" />
        {v && <span className="ln-streak" data-testid="ln-streak">🔥 {t(lang, "ln.streak", { n: v.streak })}</span>}
        {v && <span className="ln-today" data-testid="ln-today">{t(lang, "ln.today", { n: v.counts.new, r: v.counts.review, t: v.counts.total })}</span>}
      </div>
      <div className="st-tabs" role="tablist">
        {(["lessons", "cards", "practice"] as const).map((k) => <button key={k} role="tab" aria-selected={tab === k} onClick={() => setTab(k)} data-testid={"ln-tab-" + k}>{t(lang, `ln.tab.${k}` as const)}</button>)}
      </div>
      {msg && <p className="small cn-note" role="status" data-testid="ln-msg">{msg}</p>}
      {tab === "lessons" && (
        <div className="ln-path" data-testid="ln-path">
          {units.map(([unit, ls]) => (
            <section key={unit} className="ln-unit">
              <h2>{unit}</h2>
              <ol>
                {ls.map((l, i) => (
                  <li key={l.id} className={"ln-stop" + (l.done ? " done" : l.id === nextId ? " next" : "")} style={{ marginInlineStart: `${[0, 40, 70, 40][i % 4]}px` }}>
                    <button onClick={async () => { const L = await learnLesson(l.id); if (L) setOpen(L); }} data-testid={"ln-lesson-" + l.id} aria-label={`${l.title}${l.done ? " ✓" : ""}`}>{l.done ? "✓" : l.n}</button>
                    <span>{l.title}</span>
                  </li>
                ))}
              </ol>
              <button className="ghost mini" disabled={!!writing} onClick={() => void writeLesson(unit)} data-testid={"ln-write-" + unit}>{writing === unit ? t(lang, "ln.writing") : `＋ ${t(lang, "ln.writeLesson")}`}</button>
            </section>
          ))}
        </div>
      )}
      {tab === "cards" && (
        <div className="ln-cards">
          <SaveAnything lang={lang} onSaved={(m) => { setMsg(m); void load(); }} />
          <input className="ln-search" value={q} onChange={(e) => { setQ(e.target.value); void load(e.target.value); }} placeholder={t(lang, "ln.search")} aria-label={t(lang, "ln.search")} dir="auto" data-testid="ln-search" />
          <div className="ln-grid" data-testid="ln-grid">
            {(v?.cards ?? []).map((c: CardView) => (
              <article key={c.id} className="ln-tile" data-testid={"ln-card-" + c.id}>
                <b dir="auto" lang="tr">{c.front}</b><span dir="auto">{c.back}</span>
                {c.example && <small className="mute" dir="auto">“{c.example}”</small>}
                <div className="row wrap">{c.tags.map((tg) => <button key={tg} className="chip" onClick={() => { setQ(tg); void load(tg); }}>{tg}</button>)}{c.new && <span className="chip ln-newchip">{t(lang, "ln.new")}</span>}</div>
                {c.source && <small className="mute">{c.source}</small>}
              </article>
            ))}
            {v && v.cards.length === 0 && <p className="mute small">{t(lang, q ? "ln.noMatch" : "ln.noCards")}</p>}
          </div>
        </div>
      )}
      {tab === "practice" && <Practice lang={lang} onChange={() => void load()} />}
    </div>
  );
}
