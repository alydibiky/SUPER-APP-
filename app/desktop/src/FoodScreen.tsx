// Food (Ali's OK FO1–FO3): Plan (say what you like and avoid → the week, checked; one shopping list; money only for
// foods you priced), Today (meals in words or picked → calories and protein against your goal), Fridge (a photo →
// what is there → dishes). Every number comes from food_app.py (USDA table, about values).
import { useEffect, useState } from "react";
import { t, type Lang } from "./i18n";
import { firstJsonAny, foodAsk, foodCheck, foodFoods, foodGoal, foodLog, foodLook, foodPrice, foodSavePlan, foodUnlog, foodView, mealMessages, planMessages, recipeMessages, type FoodRow, type Item, type Plan, type View } from "./food";

export function FoodScreen({ lang }: { lang: Lang }) {
  const [tab, setTab] = useState<"plan" | "today" | "fridge">("plan");
  const [v, setV] = useState<View | null>(null);
  const [foods, setFoods] = useState<FoodRow[]>([]);
  const [src, setSrc] = useState("");
  const [say, setSay] = useState("");
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState("");
  const [meal, setMeal] = useState("");
  const [seen, setSeen] = useState<{ seen: string[]; foods: string[] } | null>(null);
  const [dishes, setDishes] = useState("");
  useEffect(() => { foodView().then(setV); foodFoods().then((f) => { setFoods(f.foods); setSrc(f.source); }); }, []);
  const name = (id: string) => foods.find((f) => f.id === id)?.name ?? id;

  const plan = async () => {
    setBusy(true); setMsg(""); let last: { answer: string; problems: string[] } | undefined;
    try {
      for (let i = 0; i < 3; i++) {
        const answer = await foodAsk(planMessages(say, foods, last));
        const p = firstJsonAny(answer) as Plan | null;
        const pr = p ? (await foodCheck(p)).problems : ["the answer was not a plan"];
        if (!pr.length && p) { setV(await foodSavePlan(p)); setMsg(t(lang, "fo.planned")); return; }
        last = { answer, problems: pr };
      }
      setMsg(t(lang, "fo.failed", { why: last?.problems.slice(0, 3).join("; ") ?? "" }));
    } catch (e) { setMsg(String(e)); } finally { setBusy(false); }
  };
  const logMeal = async () => {
    setBusy(true); setMsg("");
    try {
      const items = firstJsonAny(await foodAsk(mealMessages(meal, foods))) as Item[] | null;
      const r = items ? await foodLog(items, meal.slice(0, 40)) : null;
      if (!r || r.problems?.length) setMsg(t(lang, "fo.notUnderstood", { why: r?.problems?.slice(0, 2).join("; ") ?? "" }));
      else { setV(r); setMeal(""); }
    } catch (e) { setMsg(String(e)); } finally { setBusy(false); }
  };
  const pct = (a: number, b: number) => `${Math.min(100, Math.round((a / b) * 100))}%`;
  return (
    <div className="food" data-testid="food">
      <h1>{t(lang, "fo.title")}</h1>
      <div className="st-tabs" role="tablist">{(["plan", "today", "fridge"] as const).map((x) => <button key={x} role="tab" aria-selected={tab === x} onClick={() => setTab(x)} data-testid={"fo-tab-" + x}>{t(lang, `fo.tab.${x}` as const)}</button>)}</div>
      {msg && <p className="small cn-note" role="status" data-testid="fo-msg">{msg}</p>}
      {tab === "plan" && <>
        <div className="st-say"><input value={say} onChange={(e) => setSay(e.target.value)} placeholder={t(lang, "fo.sayHint")} aria-label={t(lang, "fo.sayHint")} dir="auto" data-testid="fo-say" />
          <button className="gold" disabled={busy || !say.trim()} onClick={() => void plan()} data-testid="fo-plan">{t(lang, busy ? "fo.planning" : "fo.makePlan")}</button></div>
        {v?.plan && v.totals && (
          <div className="fo-week" data-testid="fo-week">
            {v.plan.days.map((d, i) => (
              <div key={i} className="card fo-day"><b>{d.day}</b><small className="mute">{v.totals!.days[i].kcal.toLocaleString("en-US")} kcal · {v.totals!.days[i].protein} g {t(lang, "fo.protein")}</small>
                {d.meals.map((m, j) => <div key={j} className="small"><b>{m.name}</b>: {m.items.map((x) => `${name(x.food)} ${x.grams} g`).join(", ")} <span className="mute">· {v.totals!.days[i].meals[j].kcal} kcal</span></div>)}
              </div>
            ))}
          </div>
        )}
        {v?.shopping && (
          <div className="card" data-testid="fo-shop"><b>{t(lang, "fo.shopping")}</b>
            <div className="tw"><table className="st-tbl"><thead><tr><th>{t(lang, "fo.item")}</th><th className="n">{t(lang, "fo.amount")}</th><th className="n">{t(lang, "fo.pricePerKg")}</th><th className="n">EGP</th></tr></thead>
              <tbody>{v.shopping.rows.map((r) => <tr key={r.food}><td>{r.name} <span className="ar mute">{r.ar}</span></td><td className="n">{(r.grams / 1000).toFixed(2)} kg</td>
                <td className="n"><input className="fo-price" type="number" min={0} defaultValue={v.prices[r.food] ?? ""} onBlur={async (e) => setV(await foodPrice(r.food, e.target.value ? Number(e.target.value) : null))} aria-label={t(lang, "fo.pricePerKg")} data-testid={"fo-price-" + r.food} /></td>
                <td className="n">{r.egp === null ? "—" : r.egp.toFixed(2)}</td></tr>)}</tbody>
              <tfoot><tr><td colSpan={3}><b>{t(lang, "fo.total")}</b> <span className="small mute">{t(lang, "fo.priced", { p: v.shopping.priced, u: v.shopping.unpriced })}</span></td><td className="n" data-testid="fo-egp"><b>{v.shopping.egp.toFixed(2)}</b></td></tr></tfoot></table></div>
          </div>
        )}
      </>}
      {tab === "today" && v && <>
        <div className="card fo-goal" data-testid="fo-today">
          <b>{t(lang, "fo.todayLine", { k: v.today.kcal.toLocaleString("en-US"), g: v.goal.kcal.toLocaleString("en-US"), p: v.today.protein, gp: v.goal.protein })}</b>
          <div className="st-bar"><i style={{ width: pct(v.today.kcal, v.goal.kcal) }} /></div>
          <div className="st-bar"><i style={{ width: pct(v.today.protein, v.goal.protein) }} /></div>
          {v.today.items.map((x) => <div key={x.id} className="row small"><span>{x.meal}: {x.name} {x.grams} g</span><span className="grow" /><span className="mute">{x.kcal} kcal · {x.protein} g</span><button className="ghost mini" onClick={async () => setV(await foodUnlog(x.id))} aria-label={t(lang, "hm.delete")}>✕</button></div>)}
        </div>
        <div className="st-say"><input value={meal} onChange={(e) => setMeal(e.target.value)} placeholder={t(lang, "fo.mealHint")} aria-label={t(lang, "fo.mealHint")} dir="auto" data-testid="fo-meal" />
          <button className="gold" disabled={busy || !meal.trim()} onClick={() => void logMeal()} data-testid="fo-log">{t(lang, "fo.add")}</button></div>
        <details className="small"><summary>{t(lang, "fo.goal")}</summary>
          <div className="row wrap"><label>kcal <input type="number" defaultValue={v.goal.kcal} id="fo-gk" /></label><label>{t(lang, "fo.protein")} (g) <input type="number" defaultValue={v.goal.protein} id="fo-gp" /></label>
            <button className="ghost mini" onClick={async () => { const k = Number((document.getElementById("fo-gk") as HTMLInputElement).value), p = Number((document.getElementById("fo-gp") as HTMLInputElement).value); try { setV(await foodGoal(Math.round(k), Math.round(p))); } catch { setMsg(t(lang, "fo.badGoal")); } }}>{t(lang, "st.save")}</button></div></details>
      </>}
      {tab === "fridge" && <>
        <label className="ghost btnlike">📷 {t(lang, "fo.photo")}<input type="file" accept="image/jpeg,image/png" hidden onChange={async (e) => { const f = e.target.files?.[0]; if (!f) return; setBusy(true); setDishes(""); try { const s = await foodLook(f); setSeen(s); if (s.foods.length) setDishes(await foodAsk(recipeMessages(s.foods.map(name)))); } catch (er) { setMsg(String(er) === "no_model" ? t(lang, "fo.noPhotosModel") : String(er)); } finally { setBusy(false); } }} data-testid="fo-photo" /></label>
        {seen && <div className="card" data-testid="fo-seen"><b>{t(lang, "fo.seen")}</b> {seen.foods.map(name).join(", ") || "—"}{seen.seen.length > seen.foods.length && <small className="mute"> · {t(lang, "fo.notInTable", { n: seen.seen.length - seen.foods.length })}</small>}</div>}
        {dishes && <div className="card fo-dishes" dir="auto" data-testid="fo-dishes">{dishes}</div>}
      </>}
      <p className="small mute">{src}</p>
    </div>
  );
}
