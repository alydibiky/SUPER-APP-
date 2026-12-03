// Every word the user sees, in English and Egyptian Arabic. A test checks both lists have the
// same keys and the same {placeholders}, so a missing translation can never ship.
export type Lang = "en" | "ar";

export const STRINGS = {
  en: {
    "app.name": "Super App",
    "rail.all": "All",
    "rail.chat": "Chat",
    "rail.assistants": "Assistants",
    "proj.adrighem": "Adrighem",
    "proj.attune": "Attune",
    "proj.study": "Study",
    "proj.life": "Life",
    "proj.ai": "AI",
    "ini.adrighem": "A",
    "ini.attune": "At",
    "ini.study": "S",
    "ini.life": "L",
    "ini.ai": "AI",
    "side.newSession": "+ New session",
    "side.search": "Search everything",
    "side.features": "Features",
    "side.sessions": "Sessions",
    "side.noSessions": "No sessions yet.",
    "feat.engine": "Engine",
    "feat.models": "Models",
    "feat.activity": "What happened",
    "home.title": "Everything at a glance",
    "home.sub": "The engine starts quietly, repairs itself, and loads models.",
    "engine.not_installed": "Engine not installed yet",
    "engine.starting": "Engine starting…",
    "engine.ready": "Engine ready",
    "engine.restarting": "Engine restarting in {s} s",
    "engine.restartingNow": "Engine restarting…",
    "engine.gave_up": "Engine stopped after too many crashes",
    "engine.stopped": "Engine stopped",
    "engine.detail.not_installed": "The AI server (llama-server) isn't on this computer yet. It arrives with the Models screen.",
    "engine.detail.running": "Runs quietly in the background. Restarted {times} since the app opened.",
    "times.zero": "0 times",
    "times.one": "once",
    "times.two": "twice",
    "times.few": "{n} times",
    "times.many": "{n} times",
    "times.other": "{n} times",
    "engine.detail.gave_up": "It crashed more than 5 times in 10 minutes, so it is resting. Nothing was lost.",
    "engine.tryAgain": "Try again",
    "mem.title": "Model memory",
    "mem.used": "{used} GB of {budget} GB",
    "mem.none": "No models loaded yet. Loading models comes in the next step.",
    "mem.models": "Loaded: {list}",
    "act.title": "What happened",
    "act.empty": "Nothing yet.",
    "ev.started": "Engine started",
    "ev.healthy": "Engine answered: ready",
    "ev.exited": "Engine closed unexpectedly",
    "ev.stoppedAnswering": "Engine stopped answering",
    "ev.neverHealthy": "Engine didn't get ready in time",
    "ev.restarting": "Waiting {s} s, then restarting",
    "ev.gaveUp": "Too many crashes: resting until you press Try again",
    "ev.stopped": "Engine stopped",
    "ev.notInstalled": "No AI server found",
    "soon.title": "Coming in a later step",
    "soon.body": "This screen is part of the approved design. It is built after the engine is finished.",
    "box.placeholder": "Order anything… (chat arrives in a later step)",
    "models.zero": "No models loaded",
    "models.one": "1 model loaded",
    "models.two": "2 models loaded",
    "models.few": "{n} models loaded",
    "models.many": "{n} models loaded",
    "models.other": "{n} models loaded",
    "ui.lang": "عربي",
    "ui.theme.system": "Theme: Windows",
    "ui.theme.light": "Theme: light",
    "ui.theme.dark": "Theme: dark",
    "ui.demo": "Preview (no engine)",
  },
  ar: {
    "app.name": "سوبر آب",
    "rail.all": "الكل",
    "rail.chat": "شات",
    "rail.assistants": "المساعدين",
    "proj.adrighem": "أدريجم",
    "proj.attune": "أتيون",
    "proj.study": "الدراسة",
    "proj.life": "الحياة",
    "proj.ai": "الذكاء الاصطناعي",
    "ini.adrighem": "أد",
    "ini.attune": "أت",
    "ini.study": "د",
    "ini.life": "ح",
    "ini.ai": "ذ",
    "side.newSession": "+ جلسة جديدة",
    "side.search": "دوّر في كل حاجة",
    "side.features": "الأقسام",
    "side.sessions": "الجلسات",
    "side.noSessions": "لسه مفيش جلسات.",
    "feat.engine": "المحرك",
    "feat.models": "الموديلات",
    "feat.activity": "اللي حصل",
    "home.title": "كل حاجة في نظرة واحدة",
    "home.sub": "المحرك بيشتغل في الخلفية بهدوء، بيصلّح نفسه، وبيحمّل الموديلات.",
    "engine.not_installed": "المحرك لسه مش متسطّب",
    "engine.starting": "المحرك بيشتغل…",
    "engine.ready": "المحرك جاهز",
    "engine.restarting": "المحرك هيرجع يشتغل بعد {s} ثانية",
    "engine.restartingNow": "المحرك بيرجع يشتغل…",
    "engine.gave_up": "المحرك وقف بعد أعطال كتير",
    "engine.stopped": "المحرك واقف",
    "engine.detail.not_installed": "سيرفر الذكاء الاصطناعي (llama-server) لسه مش على الجهاز. هييجي مع شاشة الموديلات.",
    "engine.detail.running": "شغال في الخلفية بهدوء. رجع يشتغل من تاني: {times} من ساعة ما البرنامج فتح.",
    "times.zero": "ولا مرة",
    "times.one": "مرة واحدة",
    "times.two": "مرتين",
    "times.few": "{n} مرات",
    "times.many": "{n} مرة",
    "times.other": "{n} مرة",
    "engine.detail.gave_up": "وقع أكتر من ٥ مرات في ١٠ دقايق، فهو مستريح دلوقتي. مفيش حاجة ضاعت.",
    "engine.tryAgain": "جرّب تاني",
    "mem.title": "ذاكرة الموديلات",
    "mem.used": "{used} جيجا من {budget} جيجا",
    "mem.none": "لسه مفيش موديلات متحمّلة. تحميل الموديلات في الخطوة الجاية.",
    "mem.models": "متحمّل: {list}",
    "act.title": "اللي حصل",
    "act.empty": "لسه مفيش حاجة.",
    "ev.started": "المحرك اشتغل",
    "ev.healthy": "المحرك ردّ: جاهز",
    "ev.exited": "المحرك قفل فجأة",
    "ev.stoppedAnswering": "المحرك بطّل يرد",
    "ev.neverHealthy": "المحرك ماجهزش في الوقت",
    "ev.restarting": "مستني {s} ثانية وبعدين يرجع يشتغل",
    "ev.gaveUp": "أعطال كتير: مستريح لحد ما تدوس جرّب تاني",
    "ev.stopped": "المحرك وقف",
    "ev.notInstalled": "مفيش سيرفر ذكاء اصطناعي",
    "soon.title": "جاي في خطوة بعدين",
    "soon.body": "الشاشة دي جزء من التصميم اللي وافقت عليه. هتتعمل بعد ما المحرك يخلص.",
    "box.placeholder": "اطلب أي حاجة… (الشات جاي في خطوة بعدين)",
    "models.zero": "مفيش موديلات متحمّلة",
    "models.one": "موديل واحد متحمّل",
    "models.two": "موديلين متحمّلين",
    "models.few": "{n} موديلات متحمّلة",
    "models.many": "{n} موديل متحمّل",
    "models.other": "{n} موديل متحمّل",
    "ui.lang": "English",
    "ui.theme.system": "الشكل: زي ويندوز",
    "ui.theme.light": "الشكل: فاتح",
    "ui.theme.dark": "الشكل: غامق",
    "ui.demo": "معاينة (من غير محرك)",
  },
} as const;

export type Key = keyof (typeof STRINGS)["en"];

const EASTERN = "٠١٢٣٤٥٦٧٨٩";

/** Arabic screens show Eastern Arabic digits (١٠٠), like the approved prototype. */
export function localDigits(lang: Lang, text: string): string {
  if (lang !== "ar") return text;
  return text.replace(/[0-9]/g, (d) => EASTERN[Number(d)]).replace(/\./g, "٫");
}

/** Look up a line and fill its {placeholders}. Numbers in the values get the right digits. */
export function t(lang: Lang, key: Key, vars: Record<string, string | number> = {}): string {
  const base: string = STRINGS[lang][key] ?? STRINGS.en[key];
  return base.replace(/\{(\w+)\}/g, (m, name: string) => (name in vars ? localDigits(lang, String(vars[name])) : m));
}

/** Counting words in one shared place: the language's own plural rules decide the form.
 *  "once / twice / 3 times", "مرة واحدة / مرتين / ٣ مرات / ١١ مرة". */
export function plural(lang: Lang, base: "times" | "models", n: number): string {
  const safe = Number.isFinite(n) && n > 0 ? Math.floor(n) : 0;
  const cat = safe === 0 ? "zero" : safe === 1 ? "one" : safe === 2 ? "two" : new Intl.PluralRules(lang === "ar" ? "ar-EG" : "en").select(safe);
  const key = (["zero", "one", "two", "few", "many"].includes(cat) ? `${base}.${cat}` : `${base}.other`) as Key;
  return t(lang, key, { n: safe });
}

export const times = (lang: Lang, n: number) => plural(lang, "times", n);
