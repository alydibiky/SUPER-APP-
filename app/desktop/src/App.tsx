import { NeedsYou } from "./NeedsYou";
import { NeedsCount } from "./NeedsCount";
import { useEffect, useState } from "react";
import { getStatus, inTauri, tryAgain, type EngineEvent, type EngineStatus } from "./engine";
import { gb, percent } from "./format";
import { ModelsScreen } from "./ModelsScreen";
import { ChatScreen } from "./ChatScreen";
import { ChatList } from "./ChatList";
import { SettingsScreen } from "./SettingsScreen";
import { LearnScreen } from "./LearnScreen";
import { AutomationsScreen } from "./AutomationsScreen";
import { FilesScreen } from "./FilesScreen";
import { PcScreen } from "./PcScreen";
import { VideoScreen } from "./VideoScreen";
import { AttuneTestsScreen } from "./AttuneTestsScreen";
import { IdeasScreen } from "./IdeasScreen";
import { FoodScreen } from "./FoodScreen";
import { ScreenHelperPage } from "./ScreenHelper";
import { AutoReminders } from "./AutoReminders";
import { StudioScreen } from "./StudioScreen";
import { Wizard } from "./Wizard";
import { wizardView } from "./wizardData";
import { SkillsScreen } from "./SkillsScreen";
import { MemoryScreen } from "./MemoryScreen";
import { CorrectionsScreen } from "./CorrectionsScreen";
import { StrengthScreen } from "./StrengthScreen";
import { ActivityScreen } from "./ActivityScreen";
import { SupportMorning, SupportScreen } from "./SupportScreen";
import { LibrariesScreen } from "./LibrariesScreen";
import { OcrBar } from "./OcrParts";
import { PhoneBar } from "./PhoneSection";
import { onChat } from "./chat";
import { TranscriberScreen } from "./TranscriberScreen";
import { PdfScreen } from "./PdfScreen";
import { laterAdd, laterReady, onTranscriber, startWindowReader, trList } from "./transcriber";
import { AssistantsScreen } from "./AssistantsScreen";
import { OrganizerScreen, ProjectScreen } from "./OrganizerScreen";
import { Palette } from "./Palette";
import { listChats, onChatsChanged } from "./chat";
import { onOpenChat, onOpenSettings } from "./shortcut";
import { understand } from "./orders";
import { addEntry, realDeps, run, type Go } from "./organizer";
import { localDigits, plural, t, times, type Key, type Lang } from "./i18n";

type Theme = "system" | "light" | "dark";
type Feature = "needs" | "engine" | "models" | "skills" | "libraries" | "transcriber" | "video" | "attune" | "pdf" | "design" | "learn" | "autos" | "ideas" | "files" | "pc" | "food" | "screen" | "memory" | "corrections" | "strength" | "activity" | "support" | "settings";
type Place = "all" | "chat" | "assistants" | "adrighem" | "attune" | "study" | "life" | "ai";

const PROJECTS: { id: Place; key: Key; ini: Key; color: string }[] = [
  { id: "adrighem", key: "proj.adrighem", ini: "ini.adrighem", color: "#14837b" },
  { id: "attune", key: "proj.attune", ini: "ini.attune", color: "#d4a23a" },
  { id: "study", key: "proj.study", ini: "ini.study", color: "#3b82f6" },
  { id: "life", key: "proj.life", ini: "ini.life", color: "#e0604f" },
  { id: "ai", key: "proj.ai", ini: "ini.ai", color: "#8b5cf6" },
];

// Small helpers to remember choices in this browser only; failures are ignored on purpose.
function load<T extends string>(k: string, ok: readonly T[], d: T): T {
  try { const v = localStorage.getItem(k); return v && (ok as readonly string[]).includes(v) ? (v as T) : d; } catch { return d; }
}
function save(k: string, v: string) { try { localStorage.setItem(k, v); } catch { /* private mode */ } }

const I = {
  all: <path d="M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z" />,
  chat: <path d="M4 5h16v11H9l-5 4z" />,
  star: <path d="M12 3l2.2 6.8L21 12l-6.8 2.2L12 21l-2.2-6.8L3 12l6.8-2.2z" />,
  engine: <path d="M5 12h3l2-5 4 10 2-5h3" />,
  models: <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9zM12 12l8-4.5M12 12v9M12 12L4 7.5" />,
  activity: <path d="M5 6h14M5 12h14M5 18h9" />,
  support: <path d="M4 6h16v12H4zM4 7l8 6 8-6" />,
  skills: <path d="M6 4h9l3 3v13H6zM9 10h6M9 14h6M9 18h3" />,
  libraries: <path d="M4 4h4v16H4zM10 4h4v16h-4zM16 5l3.5-1 2.5 15.5-3.5 1z" />,
  transcriber: <path d="M12 3a3 3 0 0 1 3 3v6a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3zM5 11a7 7 0 0 0 14 0M12 18v3M8 21h8" />,
  pdf: <path d="M6 3h8l4 4v14H6zM14 3v4h4M9 12h6M9 15h6M9 18h4" />,
  design: <path d="M3 21h18M5 21V10h14v11M5 14h14M12 10v11M8 6l4-3 4 3" />,
  screen: <path d="M3 4h18v12H3zM8 20h8M12 16v4M9 8h6v4H9z" />,
  food: <path d="M7 2v8a3 3 0 0 0 3 3v9M4 2v6M10 2v6M17 2c-2 2-3 5-3 8h3v12" />,
  ideas: <path d="M9 18h6M10 21h4M12 3a6 6 0 0 0-4 10.5c.7.7 1 1.5 1 2.5h6c0-1 .3-1.8 1-2.5A6 6 0 0 0 12 3z" />,
  pc: <path d="M3 5h18v11H3zM8 20h8M12 16v4" />,
  video: <path d="M3 6h13v12H3zM16 10l5-3v10l-5-3" />,
  attune: <path d="M8 2h8v20H8zM11 18h2M4 9l2 2 3-4" />,
  needs: <path d="M6 16V11a6 6 0 0 1 12 0v5l2 2H4zM10 20a2 2 0 0 0 4 0" />,
  files: <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />,
  autos: <path d="M13 2L4 14h7l-1 8 9-12h-7z" />,
  learn: <path d="M2 8l10-5 10 5-10 5zM6 10v5c3 2.5 9 2.5 12 0v-5M22 8v6" />,
  memory: <path d="M12 4a5 5 0 0 0-5 5c0 2 1 3 2 4v3h6v-3c1-1 2-2 2-4a5 5 0 0 0-5-5zM10 20h4" />,
  corrections: <path d="M5 5h10v14H5zM8 9h4M8 12h4M15 13l2 2 4-5" />,
  strength: <path d="M4 20V10M10 20V4M16 20v-7M22 20H2" />,
  settings: <path d="M12 8.5a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7zM19 12l2-1.2-2-3.5-2.3.6-1.4-1.1L15 4.5h-4l-.4 2.3-1.4 1.1-2.3-.6-2 3.5L5 12l-1.9 1.2 2 3.5 2.3-.6 1.4 1.1.4 2.3h4l.4-2.3 1.4-1.1 2.3.6 2-3.5z" />,
};
const Icon = ({ d }: { d: React.ReactNode }) => (
  <svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinejoin="round" strokeLinecap="round" aria-hidden="true">{d}</svg>
);

function engineLine(lang: Lang, s: EngineStatus | null): string {
  if (!s) return t(lang, "engine.starting");
  if (s.state === "restarting") return s.after_ms > 0 ? t(lang, "engine.restarting", { s: Math.ceil(s.after_ms / 1000) }) : t(lang, "engine.restartingNow");
  return t(lang, `engine.${s.state}` as Key);
}

function eventLine(lang: Lang, e: EngineEvent): string {
  if (e.kind === "restarting") return t(lang, "ev.restarting", { s: Math.ceil((e.after_ms ?? 0) / 1000) });
  return t(lang, `ev.${e.kind}` as Key);
}

function clock(lang: Lang, ms: number): string {
  const s = Math.floor(ms / 1000);
  return localDigits(lang, `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`);
}

export function App() {
  const [lang, setLang] = useState<Lang>(() => load("sa_lang", ["en", "ar"] as const, "en"));
  const [theme, setTheme] = useState<Theme>(() => load("sa_theme", ["system", "light", "dark"] as const, "system"));
  const [place, setPlace] = useState<Place>("all");
  const [status, setStatus] = useState<EngineStatus | null>(null);
  const [feature, setFeature] = useState<Feature>("engine");
  const [manual, setManual] = useState<string | null>(null);
  const [boxText, setBoxText] = useState("");
  const [toChat, setToChat] = useState<{ text: string; n: number; library?: string; hear?: string[] } | null>(null);
  // LIB-U7: "Open in 📚 Libraries" from a page in the chat (n changes each time)
  const [libOpen, setLibOpen] = useState<{ lib: string; book?: number; n: number } | null>(null);
  const [trOpen, setTrOpen] = useState<{ id: string; n: number } | null>(null);
  // SK-U3: the skill chip under an answer opens that skill's page
  const [skillOpen, setSkillOpen] = useState<{ name: string; n: number } | null>(null);
  // TR-U3: a long recording sent in the chat → when it is written out, Ali's question is asked again by itself
  useEffect(() => {
    let alive = true;
    const offs: (() => void)[] = [];
    const check = () => trList().then((l) => {
      const states = Object.fromEntries(l.map((v) => [v.id, v.state]));
      for (const r of laterReady(states)) setToChat((c) => ({ text: r.text, hear: r.ids, n: (c?.n ?? 0) + 1 }));
    }).catch(() => {});
    onChat((e) => { if (e.kind === "hear_later") laterAdd(e.ids, e.text); }).then((f) => (alive ? offs.push(f) : f()));
    onTranscriber((e) => { if (e.view && (e.view.state === "done" || e.view.state === "failed")) check(); }).then((f) => (alive ? offs.push(f) : f()));
    check();
    return () => { alive = false; offs.forEach((f) => f()); };
  }, []);
  // 🎙 m4a/mp3/video recordings are opened by the window's own reader, whichever screen is showing
  useEffect(() => { startWindowReader(); }, []);
  // the phone added a turn: the chat list shows it (newest first)
  useEffect(() => {
    let off: (() => void) | undefined;
    let alive = true;
    onChatsChanged(() => setChatTick((n) => n + 1)).then((f) => { if (alive) off = f; else f(); });
    return () => { alive = false; off?.(); };
  }, []);
  // K1 + Q1: the ask box's "Open in the app" opens its chat here; the clock icon's "Shortcut settings…" opens Settings
  useEffect(() => {
    const offs: (() => void)[] = [];
    let alive = true;
    const keep = (p: Promise<() => void>) => p.then((f) => { if (alive) offs.push(f); else f(); });
    keep(onOpenChat((id) => { setOrg(false); setChatOpen((o) => ({ id, n: (o?.n ?? 0) + 1 })); setPlace("chat"); }));
    keep(onOpenSettings(() => { setFeature("settings"); setPlace("all"); setTimeout(() => document.getElementById("set-keys")?.scrollIntoView({ block: "start" }), 50); }));
    return () => { alive = false; offs.forEach((f) => f()); };
  }, []);
  // Saved chats: the side list asks the chat screen to open one or start fresh; the screen says when it saved.
  const [chatOpen, setChatOpen] = useState<{ id: string; n: number } | null>(null);
  const [chatFresh, setChatFresh] = useState(0);
  const [chatId, setChatId] = useState<string | null>(null);
  const [chatTick, setChatTick] = useState(0);
  const [chatBusy, setChatBusy] = useState(false);
  // W-U1: the first-run wizard (null = closed). W-U5: Settings opens it again. Previews show it only when asked.
  const [wiz, setWiz] = useState<number | null>(null);
  useEffect(() => {
    if (!inTauri() && !(window as unknown as { __previewWizard?: boolean }).__previewWizard) return;
    wizardView().then((v) => {
      // IN3: after the app restarted for a new models drive, the wizard opens again on the models screen
      let at = 0;
      try { at = Number(localStorage.getItem("sa_wiz_step")) || 0; localStorage.removeItem("sa_wiz_step"); } catch { /* private mode */ }
      if (!v.done) setWiz(Math.min(2, Math.max(0, at)));
    }).catch(() => {});
  }, []);
  // U10–U11: the Organizer chat (pinned at the top of Chat) and orders typed in any box.
  const [org, setOrg] = useState(false);
  const [orgTick, setOrgTick] = useState(0);
  const goTo = (g: Go) => {
    if (g.chat) { setOrg(false); setChatOpen((o) => ({ id: g.chat!, n: (o?.n ?? 0) + 1 })); setPlace("chat"); return; }
    if (g.place === "chat") setOrg(false);
    if (g.feature) setFeature(g.feature);
    setPlace(g.place);
  };
  // SH2: other screens ask to go somewhere (Settings → Phone link → Open in PDF / Ask about it)
  useEffect(() => {
    const on = (e: Event) => { const g = (e as CustomEvent<Go>).detail; if (g) goTo(g); };
    window.addEventListener("sa-go", on);
    return () => window.removeEventListener("sa-go", on);
  }); // eslint-disable-line react-hooks/exhaustive-deps
  /** A clear order is carried out (and written in the Organizer); anything else is a question: false. */
  const tryOrder = async (text: string): Promise<boolean> => {
    const o = understand(text, await listChats("").catch(() => []));
    if (!o) return false;
    const r = await run(o, realDeps(status?.state ?? "starting"));
    addEntry({ said: text, at: Date.now(), lines: r.lines });
    setOrgTick((n) => n + 1);
    setChatTick((n) => n + 1);
    if (r.go) goTo(r.go);
    else { setOrg(true); setPlace("chat"); }
    return true;
  };
  // The command bar (Ctrl K from any screen; on the Chat page Ctrl K keeps searching the chats, as built in Lesson 20).
  const [pal, setPal] = useState(false);
  useEffect(() => {
    const k = (e: KeyboardEvent) => {
      if (!((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") || (place === "chat" && !org)) return;
      e.preventDefault();
      setPal(true);
    };
    window.addEventListener("keydown", k);
    return () => window.removeEventListener("keydown", k);
  }, [place, org]);
  const palText = (text: string) => {
    setPal(false);
    tryOrder(text).catch(() => false).then((done) => {
      if (!done) { setToChat((c) => ({ text, n: (c?.n ?? 0) + 1 })); setOrg(false); setPlace("chat"); }
    });
  };
  // The type box on every screen: an order is carried out; anything else goes to the Chat and opens it.
  const fromBox = () => {
    const text = boxText;
    if (!text.trim()) return;
    setBoxText("");
    tryOrder(text).catch(() => false).then((done) => {
      if (!done) { setToChat((c) => ({ text, n: (c?.n ?? 0) + 1 })); setOrg(false); setPlace("chat"); }
    });
  };

  useEffect(() => {
    document.documentElement.lang = lang;
    document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
    document.title = t(lang, "app.name");
    save("sa_lang", lang);
  }, [lang]);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    save("sa_theme", theme);
  }, [theme]);

  // Ask the engine how it is every 2 seconds. Cheap: it only reads a few numbers.
  useEffect(() => {
    let alive = true;
    const tick = () => getStatus().then((s) => alive && setStatus(s)).catch(() => {});
    tick();
    const id = window.setInterval(tick, 2000);
    return () => { alive = false; window.clearInterval(id); };
  }, []);

  const state = status?.state ?? "starting";
  const n = (x: number) => localDigits(lang, String(x));
  const used = gb(status?.used_mb ?? 0);
  const budget = gb(status?.budget_mb ?? 96 * 1024);
  const nextTheme: Record<Theme, Theme> = { system: "light", light: "dark", dark: "system" };

  const railBtn = (id: Place, label: string, icon: React.ReactNode, color?: string, initial?: string) => (
    <button key={id} className={"railbtn" + (place === id ? " on" : "")} onClick={() => setPlace(id)} title={label} aria-label={label} aria-current={place === id}>
      {color ? <span className="proj" style={{ background: color }}>{initial}</span> : <Icon d={icon} />}
      <small>{label}</small>
    </button>
  );

  return (
    <div className="win">
      <AutoReminders lang={lang} />
      {pal && <Palette lang={lang} onClose={() => setPal(false)} onGo={(g) => { setPal(false); goTo(g); }} onText={palText} />}
      {wiz !== null && <Wizard lang={lang} setLang={setLang} start={wiz} onClose={(chat) => { setWiz(null); if (chat) setPlace("chat"); }} />}
      <nav className="rail">
        <div className="logo" aria-hidden="true">S</div>
        {railBtn("all", t(lang, "rail.all"), I.all)}
        {railBtn("chat", t(lang, "rail.chat"), I.chat)}
        {railBtn("assistants", t(lang, "rail.assistants"), I.star)}
        <hr />
        {PROJECTS.map((p) => railBtn(p.id, t(lang, p.key), null, p.color, t(lang, p.ini)))}
        <div className="grow" />
        <button className="railbtn mini" onClick={() => setLang(lang === "en" ? "ar" : "en")}>{t(lang, "ui.lang")}</button>
        <button className="railbtn mini" onClick={() => setTheme(nextTheme[theme])}>{t(lang, `ui.theme.${theme}` as Key)}</button>
      </nav>

      <aside className="side">
        {place === "chat" ? (
          <ChatList lang={lang} tick={chatTick} current={org ? null : chatId} working={chatBusy} organizer={org} onOrganizer={() => setOrg(true)}
            onOpen={(id) => { setOrg(false); setChatOpen((o) => ({ id, n: (o?.n ?? 0) + 1 })); }} onNew={() => { setOrg(false); setChatFresh((n) => n + 1); }} />
        ) : (<>
        <button className="gold wide">{t(lang, "side.newSession")}</button>
        <input className="search" readOnly placeholder={t(lang, "side.search") + "  (Ctrl K)"} aria-label={t(lang, "side.search")} onFocus={(e) => { e.currentTarget.blur(); setPal(true); }} onClick={() => setPal(true)} data-testid="search-everything" />
        <h3>{t(lang, "side.features")}</h3>
        <button className={"feat" + (place === "all" && feature === "needs" ? " on" : "")} aria-current={place === "all" && feature === "needs"} onClick={() => { setFeature("needs"); setPlace("all"); }} data-testid="feat-needs"><Icon d={I.needs} />{t(lang, "feat.needs")}<NeedsCount /></button>
        <button className={"feat" + (place === "all" && feature === "engine" ? " on" : "")} aria-current={place === "all" && feature === "engine"} onClick={() => { setFeature("engine"); setPlace("all"); }}><Icon d={I.engine} />{t(lang, "feat.engine")}</button>
        <button className={"feat" + (place === "all" && feature === "models" ? " on" : "")} aria-current={place === "all" && feature === "models"} onClick={() => { setFeature("models"); setPlace("all"); }} data-testid="feat-models"><Icon d={I.models} />{t(lang, "feat.models")}</button>
        <button className={"feat" + (place === "all" && feature === "skills" ? " on" : "")} aria-current={place === "all" && feature === "skills"} onClick={() => { setFeature("skills"); setPlace("all"); }} data-testid="feat-skills"><Icon d={I.skills} />{t(lang, "feat.skills")}</button>
        <button className={"feat" + (place === "all" && feature === "libraries" ? " on" : "")} aria-current={place === "all" && feature === "libraries"} onClick={() => { setFeature("libraries"); setPlace("all"); }} data-testid="feat-libraries"><Icon d={I.libraries} />{t(lang, "feat.libraries")}</button>
        <button className={"feat" + (place === "all" && feature === "transcriber" ? " on" : "")} aria-current={place === "all" && feature === "transcriber"} onClick={() => { setFeature("transcriber"); setPlace("all"); }} data-testid="feat-transcriber"><Icon d={I.transcriber} />{t(lang, "feat.transcriber")}</button>
        <button className={"feat" + (place === "all" && feature === "video" ? " on" : "")} aria-current={place === "all" && feature === "video"} onClick={() => { setFeature("video"); setPlace("all"); }} data-testid="feat-video"><Icon d={I.video} />{t(lang, "feat.video")}</button>
        <button className={"feat" + (place === "all" && feature === "attune" ? " on" : "")} aria-current={place === "all" && feature === "attune"} onClick={() => { setFeature("attune"); setPlace("all"); }} data-testid="feat-attune"><Icon d={I.attune} />{t(lang, "feat.attune")}</button>
        <button className={"feat" + (place === "all" && feature === "pdf" ? " on" : "")} aria-current={place === "all" && feature === "pdf"} onClick={() => { setFeature("pdf"); setPlace("all"); }} data-testid="feat-pdf"><Icon d={I.pdf} />{t(lang, "feat.pdf")}</button>
        <button className={"feat" + (place === "all" && feature === "design" ? " on" : "")} aria-current={place === "all" && feature === "design"} onClick={() => { setFeature("design"); setPlace("all"); }} data-testid="feat-design"><Icon d={I.design} />{t(lang, "feat.design")}</button>
        <button className={"feat" + (place === "all" && feature === "learn" ? " on" : "")} aria-current={place === "all" && feature === "learn"} onClick={() => { setFeature("learn"); setPlace("all"); }} data-testid="feat-learn"><Icon d={I.learn} />{t(lang, "feat.learn")}</button>
        <button className={"feat" + (place === "all" && feature === "autos" ? " on" : "")} aria-current={place === "all" && feature === "autos"} onClick={() => { setFeature("autos"); setPlace("all"); }} data-testid="feat-autos"><Icon d={I.autos} />{t(lang, "feat.autos")}</button>
        <button className={"feat" + (place === "all" && feature === "ideas" ? " on" : "")} aria-current={place === "all" && feature === "ideas"} onClick={() => { setFeature("ideas"); setPlace("all"); }} data-testid="feat-ideas"><Icon d={I.ideas} />{t(lang, "feat.ideas")}</button>
        <button className={"feat" + (place === "all" && feature === "files" ? " on" : "")} aria-current={place === "all" && feature === "files"} onClick={() => { setFeature("files"); setPlace("all"); }} data-testid="feat-files"><Icon d={I.files} />{t(lang, "feat.files")}</button>
        <button className={"feat" + (place === "all" && feature === "pc" ? " on" : "")} aria-current={place === "all" && feature === "pc"} onClick={() => { setFeature("pc"); setPlace("all"); }} data-testid="feat-pc"><Icon d={I.pc} />{t(lang, "feat.pc")}</button>
        <button className={"feat" + (place === "all" && feature === "food" ? " on" : "")} aria-current={place === "all" && feature === "food"} onClick={() => { setFeature("food"); setPlace("all"); }} data-testid="feat-food"><Icon d={I.food} />{t(lang, "feat.food")}</button>
        <button className={"feat" + (place === "all" && feature === "screen" ? " on" : "")} aria-current={place === "all" && feature === "screen"} onClick={() => { setFeature("screen"); setPlace("all"); }} data-testid="feat-screen"><Icon d={I.screen} />{t(lang, "feat.screen")}</button>
        <button className={"feat" + (place === "all" && feature === "memory" ? " on" : "")} aria-current={place === "all" && feature === "memory"} onClick={() => { setFeature("memory"); setPlace("all"); }} data-testid="feat-memory"><Icon d={I.memory} />{t(lang, "feat.memory")}</button>
        <button className={"feat" + (place === "all" && feature === "corrections" ? " on" : "")} aria-current={place === "all" && feature === "corrections"} onClick={() => { setFeature("corrections"); setPlace("all"); }} data-testid="feat-corrections"><Icon d={I.corrections} />{t(lang, "feat.corrections")}</button>
        <button className={"feat" + (place === "all" && feature === "strength" ? " on" : "")} aria-current={place === "all" && feature === "strength"} onClick={() => { setFeature("strength"); setPlace("all"); }} data-testid="feat-strength"><Icon d={I.strength} />{t(lang, "feat.strength")}</button>
        <button className={"feat" + (place === "all" && feature === "activity" ? " on" : "")} aria-current={place === "all" && feature === "activity"} onClick={() => { setFeature("activity"); setPlace("all"); }} data-testid="feat-activity"><Icon d={I.activity} />{t(lang, "feat.activity")}</button>
        <button className={"feat" + (place === "all" && feature === "support" ? " on" : "")} aria-current={place === "all" && feature === "support"} onClick={() => { setFeature("support"); setPlace("all"); }} data-testid="feat-support"><Icon d={I.support} />{t(lang, "feat.support")}</button>
        <button className={"feat" + (place === "all" && feature === "settings" ? " on" : "")} aria-current={place === "all" && feature === "settings"} onClick={() => { setFeature("settings"); setPlace("all"); }} data-testid="feat-settings"><Icon d={I.settings} />{t(lang, "feat.settings")}</button>
        <h3>{t(lang, "side.sessions")}</h3>
        <p className="mute small">{t(lang, "side.noSessions")}</p>
        </>)}
      </aside>

      <main className="main">
        {/* The chat stays alive while other screens are open, so an answer keeps going. */}
        <div className="page" hidden={place !== "chat" || org}>
          <ChatScreen lang={lang} onOrder={tryOrder} first={toChat} open={chatOpen} fresh={chatFresh} onOpenModels={() => { setFeature("models"); setPlace("all"); }}
            onOpenSettings={() => { setFeature("settings"); setPlace("all"); }}
            onOpenCorrections={() => { setFeature("corrections"); setPlace("all"); }}
            onOpenSkill={(name) => { setSkillOpen((o) => ({ name, n: (o?.n ?? 0) + 1 })); setFeature("skills"); setPlace("all"); }}
            onOpenTranscriber={(id) => { if (id) setTrOpen((o) => ({ id, n: (o?.n ?? 0) + 1 })); setFeature("transcriber"); setPlace("all"); }}
            onOpenLibrary={(lib, book) => { setLibOpen((o) => ({ lib, book, n: (o?.n ?? 0) + 1 })); setFeature("libraries"); setPlace("all"); }}
            onSaved={(id) => { setChatId(id); setChatTick((n) => n + 1); }} onWorking={setChatBusy} />
        </div>
        {place === "chat" && org && (
          <div className="page">
            <OrganizerScreen lang={lang} tick={orgTick} engine={status?.state ?? "starting"} onGo={goTo}
              onToChat={(text) => { setToChat((c) => ({ text, n: (c?.n ?? 0) + 1 })); setOrg(false); }} onChanged={() => setChatTick((n) => n + 1)} />
          </div>
        )}
        <div className="page" key={place + feature} hidden={place === "chat"}>
          {place === "assistants" ? (
            <AssistantsScreen lang={lang} />
          ) : place === "all" && feature === "models" ? (
            <ModelsScreen lang={lang} status={status} onManual={setManual} />
          ) : place === "all" && feature === "skills" ? (
            <SkillsScreen lang={lang} open={skillOpen} onCreate={() => { setToChat({ text: t(lang, "skills.createMsg"), n: (toChat?.n ?? 0) + 1 }); setPlace("chat"); }}
              onEdit={(name) => { setToChat({ text: t(lang, "skills.editMsg", { name }), n: (toChat?.n ?? 0) + 1 }); setPlace("chat"); }}
              onOpenChat={(id) => { setOrg(false); setChatOpen((o) => ({ id, n: (o?.n ?? 0) + 1 })); setPlace("chat"); }} />
          ) : place === "all" && feature === "libraries" ? (
            <LibrariesScreen lang={lang} open={libOpen} chatBusy={chatBusy} onAsk={(text, library) => setToChat((c) => ({ text, library, n: (c?.n ?? 0) + 1 }))} />
          ) : place === "all" && feature === "transcriber" ? (
            <TranscriberScreen lang={lang} open={trOpen} />
          ) : place === "all" && feature === "pdf" ? (
            <PdfScreen lang={lang} onAsk={() => { setOrg(false); setPlace("chat"); }} onOpenModels={() => { setFeature("models"); setPlace("all"); }} />
          ) : place === "all" && feature === "memory" ? (
            <MemoryScreen lang={lang} />
          ) : place === "all" && feature === "corrections" ? (
            <CorrectionsScreen lang={lang} />
          ) : place === "all" && feature === "strength" ? (
            <StrengthScreen lang={lang} />
          ) : place === "all" && feature === "activity" ? (
            <ActivityScreen lang={lang} />
) : place === "all" && feature === "support" ? (
            <SupportScreen lang={lang} onAsk={(text) => { setToChat((c) => ({ text, n: (c?.n ?? 0) + 1 })); setOrg(false); setPlace("chat"); }} />
) : place === "all" && feature === "screen" ? (
        <ScreenHelperPage lang={lang} />
      ) : place === "all" && feature === "food" ? (
        <FoodScreen lang={lang} />
      ) : place === "all" && feature === "ideas" ? (
        <IdeasScreen lang={lang} />
      ) : place === "all" && feature === "files" ? (
        <FilesScreen lang={lang} />
      ) : place === "all" && feature === "needs" ? (
        <NeedsYou lang={lang} onChat={(text) => { setToChat({ text, n: (toChat?.n ?? 0) + 1 }); setPlace("chat"); }} onOpenChat={(id) => { setOrg(false); setChatOpen((o) => ({ id, n: (o?.n ?? 0) + 1 })); setPlace("chat"); }} />
      ) : place === "all" && feature === "attune" ? (
        <AttuneTestsScreen lang={lang} />
      ) : place === "all" && feature === "video" ? (
        <VideoScreen lang={lang} />
      ) : place === "all" && feature === "pc" ? (
        <PcScreen lang={lang} />
      ) : place === "all" && feature === "autos" ? (
        <AutomationsScreen lang={lang} onChat={(text) => { setToChat({ text, n: (toChat?.n ?? 0) + 1 }); setPlace("chat"); }} onOpenChat={(id) => { setOrg(false); setChatOpen((o) => ({ id, n: (o?.n ?? 0) + 1 })); setPlace("chat"); }} />
      ) : place === "all" && feature === "learn" ? (
        <LearnScreen lang={lang} />
      ) : place === "all" && feature === "design" ? (
            <StudioScreen lang={lang} />
) : place === "all" && feature === "settings" ? (
            <SettingsScreen lang={lang} onWizard={() => setWiz(0)} />
          ) : place === "all" ? (
            <>
              <header>
                <h1>{t(lang, "home.title")}</h1>
                <p className="mute">{t(lang, "home.sub")}</p>
              </header>

              <section className={"card engine " + state} data-testid="engine-card">
                <div className="row">
                  <span className={"dot " + state} />
                  <h2>{engineLine(lang, status)}</h2>
                  {state === "gave_up" && <button className="gold" onClick={() => tryAgain()}>{t(lang, "engine.tryAgain")}</button>}
                </div>
                <p className="mute">
                  {state === "not_installed" ? t(lang, "engine.detail.not_installed")
                    : state === "gave_up" ? t(lang, "engine.detail.gave_up")
                    : t(lang, "engine.detail.running", { times: times(lang, status?.restarts ?? 0) })}
                </p>
              </section>

              <SupportMorning lang={lang} onOpen={() => { setFeature("support"); setPlace("all"); }} />

              <div className="grid">
                <section className="card">
                  <h3>{t(lang, "mem.title")}</h3>
                  <div className="big">{t(lang, "mem.used", { used, budget })}</div>
                  <div className="bar" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(percent(status?.used_mb ?? 0, status?.budget_mb ?? 1))}>
                    <i style={{ inlineSize: percent(status?.used_mb ?? 0, status?.budget_mb ?? 1) + "%" }} />
                  </div>
                  <p className="mute small">{status && status.models.length > 0 ? t(lang, "mem.models", { list: status.models.join(", ") }) : t(lang, "mem.none")}</p>
                </section>

                <section className="card">
                  <h3>{t(lang, "act.title")}</h3>
                  {status && status.events.length > 0 ? (
                    <ol className="events">
                      {status.events.slice(-6).reverse().map((e, i) => (
                        <li key={i}><time dir="ltr">{clock(lang, e.at_ms)}</time>{eventLine(lang, e)}</li>
                      ))}
                    </ol>
                  ) : <p className="mute small">{t(lang, "act.empty")}</p>}
                </section>
              </div>
            </>
          ) : PROJECTS.some((p) => p.id === place) ? (
            <ProjectScreen lang={lang} project={place} name={t(lang, PROJECTS.find((p) => p.id === place)!.key)} color={PROJECTS.find((p) => p.id === place)!.color}
              tick={chatTick} onOpen={(id) => goTo({ place: "chat", chat: id })} />
          ) : (
            <div className="soon">
              <h1>{t(lang, "soon.title")}</h1>
              <p className="mute">{t(lang, "soon.body")}</p>
            </div>
          )}
        </div>
        {place !== "chat" && (
          <form className="box" onSubmit={(e) => { e.preventDefault(); fromBox(); }}>
            <input value={boxText} onChange={(e) => setBoxText(e.target.value)} dir="auto" placeholder={t(lang, "box.placeholder")} aria-label={t(lang, "box.placeholder")} data-testid="type-box" />
          </form>
        )}
      </main>

      <footer className="status" data-testid="status-bar">
        <span className="engine"><span className={"dot " + state} /><span className="cut">{engineLine(lang, status)}</span></span>
        {/* "sb-wide": only when the window has room (a narrow window keeps the engine, OCR, phone and demo) */}
        <span className="sb-wide">{t(lang, "mem.used", { used, budget })}</span>
        <span className="sb-wide">{plural(lang, "models", status?.models.length ?? 0)}</span>
        <span className="sb-wide" data-testid="status-mode">{manual ? t(lang, "mdl.manualStatus", { model: manual }) : t(lang, "mdl.auto")}</span>
        <OcrBar lang={lang} />
        <PhoneBar lang={lang} />
        {status?.preview && <span className="tag">{t(lang, "ui.demo")}</span>}
        <span className="grow" />
        <span className="sb-wide">{n(0)}.{n(1)}.{n(0)}</span>
      </footer>
    </div>
  );
}
