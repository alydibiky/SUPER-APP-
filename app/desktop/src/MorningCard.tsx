// LN-U5 (FD2): the morning card on the main screen: "Turkish: 17 cards today (5 new + 12 review) · Start", with the
// streak. Shown only when cards are due; the numbers come from learn_app.py (FSRS, Ali's own day).
import { useEffect, useState } from "react";
import { inTauri } from "./engine";
import { t, type Lang } from "./i18n";
import { learnMorning } from "./learn";

export function MorningCard({ lang }: { lang: Lang }) {
  const [m, setM] = useState<Awaited<ReturnType<typeof learnMorning>> | null>(null);
  useEffect(() => {
    // the preview shows it only when asked (sa_pv_learn_morning), so other screens' pictures stay the same
    let show = inTauri();
    try { show ||= localStorage.getItem("sa_pv_learn_morning") === "1"; } catch { /* private */ }
    if (show) learnMorning().then(setM).catch(() => setM(null));
  }, []);
  if (!m || m.total === 0) return null;
  return (
    <div className="card ln-morning" data-testid="ln-morning">
      <span>📚 {t(lang, "ln.morning", { d: m.deck, t: m.total, n: m.new, r: m.review })}</span>
      {m.streak > 0 && <span className="ln-streak">🔥 {t(lang, "ln.streak", { n: m.streak })}</span>}
      <span className="grow" />
      <button className="gold" onClick={() => window.dispatchEvent(new CustomEvent("sa-go", { detail: { place: "all", feature: "learn" } }))} data-testid="ln-morning-start">{t(lang, "ln.start")}</button>
    </div>
  );
}
