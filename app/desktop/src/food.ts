// Food ↔ the laptop (src-tauri/src/food_desk.rs → sidecar/food/food_app.py decides every number: the USDA table,
// totals, the shopping list, money only for foods Ali priced). Outside the app a small stand-in plays an example
// with the same table values for the foods it uses.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface Item { food: string; grams: number }
export interface Plan { days: { day: string; meals: { name: string; items: Item[] }[] }[] }
export interface FoodRow { id: string; name: string; ar: string; kcal: number; protein: number }
export interface View {
  goal: { kcal: number; protein: number }; prices: Record<string, number>; plan: Plan | null;
  today: { date: string; kcal: number; protein: number; items: { id: string; food: string; name: string; grams: number; meal: string; kcal: number; protein: number }[] };
  totals?: { days: { day: string; kcal: number; protein: number; meals: { name: string; kcal: number; protein: number }[] }[] };
  shopping?: { rows: { food: string; name: string; ar: string; grams: number; egp: number | null }[]; egp: number; priced: number; unpriced: number };
}
export interface Msg { role: string; content: string }

const now = () => new Date().toISOString();
async function call<T>(req: Record<string, unknown>): Promise<T> {
  if (inTauri()) return invoke<T>("food", { req: { now: now(), ...req } });
  return preview(req) as T;
}
export const foodView = () => call<View>({ cmd: "view" });
export const foodFoods = () => call<{ foods: FoodRow[]; source: string }>({ cmd: "foods" });
export const foodCheck = (plan: unknown) => call<{ problems: string[] }>({ cmd: "check_plan", plan });
export const foodSavePlan = (plan: Plan) => call<View & { problems?: string[] }>({ cmd: "save_plan", plan });
export const foodPrice = (food: string, egp_per_kg: number | null) => call<View>({ cmd: "price", food, egp_per_kg });
export const foodLog = (items: Item[], meal: string) => call<View & { problems?: string[] }>({ cmd: "log", items, meal });
export const foodUnlog = (id: string) => call<View>({ cmd: "unlog", id });
export const foodGoal = (kcal: number, protein: number) => call<View>({ cmd: "goal", kcal, protein });
export async function foodAsk(msgs: Msg[]): Promise<string> {
  if (inTauri()) return invoke<string>("food_ask", { msgs });
  await new Promise((r) => setTimeout(r, 150));
  return msgs.some((m) => m.content.includes("(MEAL)")) ? '[{"food":"egg","grams":100},{"food":"pita","grams":80}]' : JSON.stringify(PV_PLAN);
}
export async function foodLook(file: Blob): Promise<{ seen: string[]; foods: string[] }> {
  const b64 = await new Promise<string>((ok, bad) => { const r = new FileReader(); r.onload = () => ok(String(r.result).split(",")[1] ?? ""); r.onerror = () => bad(r.error); r.readAsDataURL(file); });
  if (inTauri()) return invoke("food_look", { b64, mime: file.type === "image/png" ? "image/png" : "image/jpeg" });
  return { seen: ["eggs", "tomatoes", "white cheese", "bread"], foods: ["egg", "tomato", "feta", "pita"] };
}

export function planMessages(text: string, foods: FoodRow[], last?: { answer: string; problems: string[] }): Msg[] {
  const sys = `Plan a week of meals for an Egyptian household. Use ONLY these food ids (grams per item): ${foods.map((f) => `${f.id} (${f.name})`).join(", ")}.
Answer with ONE JSON object only: {"days":[{"day":"Sat","meals":[{"name":"Breakfast","items":[{"food":"<id>","grams":<1-2000>}]}]}, … 7 days Sat to Fri]}.`;
  const m: Msg[] = [{ role: "system", content: sys }, { role: "user", content: text.trim() }];
  if (last) { m.push({ role: "assistant", content: last.answer }); m.push({ role: "user", content: `Problems: ${last.problems.slice(0, 6).join("; ")}. Fix them and answer with the whole JSON again.` }); }
  return m;
}
export function mealMessages(text: string, foods: FoodRow[]): Msg[] {
  return [{ role: "system", content: `Turn the meal the person describes into items (MEAL). Use ONLY these food ids: ${foods.map((f) => f.id).join(", ")}. Estimate grams (an egg is about 50 g, a baladi loaf about 90 g). Answer with a JSON list only: [{"food":"<id>","grams":<number>}].` },
    { role: "user", content: text.trim() }];
}
export function recipeMessages(have: string[]): Msg[] {
  return [{ role: "system", content: "Suggest 3 simple Egyptian home dishes that can be made mainly from these foods (plus salt, spices and oil). For each: the name, the minutes, and 3-5 short steps. Plain text, short." },
    { role: "user", content: have.join(", ") }];
}
export function firstJsonAny(s: string): unknown {
  const a = s.search(/[[{]/); if (a < 0) return null;
  const open = s[a], close = open === "[" ? "]" : "}"; let d = 0, str = false, esc = false;
  for (let i = a; i < s.length; i++) { const c = s[i]; if (str) { if (esc) esc = false; else if (c === "\\") esc = true; else if (c === '"') str = false; continue; }
    if (c === '"') str = true; else if (c === open) d++; else if (c === close && --d === 0) { try { return JSON.parse(s.slice(a, i + 1)); } catch { return null; } } }
  return null;
}

// ---- preview only ---------------------------------------------------------------------------------------------
const PVF: FoodRow[] = [{ id: "egg", name: "Egg, boiled", ar: "بيض", kcal: 155, protein: 13 }, { id: "pita", name: "Bread, pita (baladi-style)", ar: "عيش", kcal: 275, protein: 9.1 },
  { id: "ful", name: "Fava beans (ful), cooked", ar: "فول", kcal: 110, protein: 7.6 }, { id: "chicken", name: "Chicken breast, roasted", ar: "صدر فراخ", kcal: 165, protein: 31 },
  { id: "rice", name: "Rice, white, cooked", ar: "أرز", kcal: 130, protein: 2.7 }, { id: "tomato", name: "Tomato", ar: "طماطم", kcal: 18, protein: 0.9 },
  { id: "feta", name: "White cheese (feta)", ar: "جبنة بيضا", kcal: 264, protein: 14 }, { id: "banana", name: "Banana", ar: "موز", kcal: 89, protein: 1.1 }];
const PV_PLAN: Plan = { days: ["Sat", "Sun"].map((day) => ({ day, meals: [
  { name: "Breakfast", items: [{ food: "ful", grams: 200 }, { food: "pita", grams: 90 }, { food: "egg", grams: 50 }] },
  { name: "Lunch", items: [{ food: "chicken", grams: 150 }, { food: "rice", grams: 200 }, { food: "tomato", grams: 100 }] },
  { name: "Dinner", items: [{ food: "feta", grams: 60 }, { food: "pita", grams: 90 }, { food: "banana", grams: 120 }] }] })) };
const pvs = { plan: null as Plan | null, prices: {} as Record<string, number>, log: [] as { id: string; food: string; grams: number; meal: string }[], goal: { kcal: 2200, protein: 100 } };
const F = (id: string) => PVF.find((f) => f.id === id)!;
const k = (i: Item) => (i.grams * F(i.food).kcal) / 100, p = (i: Item) => (i.grams * F(i.food).protein) / 100;
const r1 = (x: number) => Math.round((x + 1e-9) * 10) / 10;
function pview(): View {
  const v: View = { goal: pvs.goal, prices: pvs.prices, plan: pvs.plan, today: { date: now().slice(0, 10), kcal: Math.round(pvs.log.reduce((a, x) => a + k(x), 0)), protein: r1(pvs.log.reduce((a, x) => a + p(x), 0)),
    items: pvs.log.map((x) => ({ ...x, name: F(x.food).name, kcal: Math.round(k(x)), protein: r1(p(x)) })) } };
  if (pvs.plan) {
    v.totals = { days: pvs.plan.days.map((d) => ({ day: d.day, kcal: Math.round(d.meals.flatMap((m) => m.items).reduce((a, i) => a + k(i), 0)), protein: r1(d.meals.flatMap((m) => m.items).reduce((a, i) => a + p(i), 0)),
      meals: d.meals.map((m) => ({ name: m.name, kcal: Math.round(m.items.reduce((a, i) => a + k(i), 0)), protein: r1(m.items.reduce((a, i) => a + p(i), 0)) })) })) };
    const g: Record<string, number> = {}; pvs.plan.days.forEach((d) => d.meals.forEach((m) => m.items.forEach((i) => { g[i.food] = (g[i.food] ?? 0) + i.grams; })));
    const rows = Object.entries(g).map(([f, gr]) => ({ food: f, name: F(f).name, ar: F(f).ar, grams: gr, egp: pvs.prices[f] ? Math.round(pvs.prices[f] * gr / 10) / 100 : null }));
    const priced = rows.filter((r) => r.egp !== null);
    v.shopping = { rows, egp: Math.round(priced.reduce((a, r) => a + (r.egp ?? 0), 0) * 100) / 100, priced: priced.length, unpriced: rows.length - priced.length };
  }
  return v;
}
function preview(req: Record<string, unknown>): unknown {
  switch (req.cmd) {
    case "foods": return { foods: PVF, source: "USDA FoodData Central (SR Legacy), public domain — about values per 100 g" };
    case "check_plan": return { problems: [] };
    case "save_plan": pvs.plan = req.plan as Plan; return pview();
    case "price": if (req.egp_per_kg) pvs.prices[String(req.food)] = Number(req.egp_per_kg); else delete pvs.prices[String(req.food)]; return pview();
    case "log": (req.items as Item[]).forEach((i) => pvs.log.push({ ...i, id: Math.random().toString(36).slice(2, 8), meal: String(req.meal) })); return pview();
    case "unlog": pvs.log = pvs.log.filter((x) => x.id !== req.id); return pview();
    case "goal": pvs.goal = { kcal: Number(req.kcal), protein: Number(req.protein) }; return pview();
    default: return pview();
  }
}
