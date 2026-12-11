"""Food helper (Ali's OK FO1–FO3, mockups/rest_combined.html). One JSON request on stdin, one answer on stdout;
Ali's food file is food.json in the app's folder. The AI proposes (a week's plan, what a photo shows, a meal in
words); code decides every number:
- a plan or a meal is checked: only foods in the table (foods.json: USDA FoodData Central, public domain, about
  values per 100 g), grams 1–2000; calories and protein worked out here, per meal, per day;
- the shopping list = the week's grams per food, added up; money only for foods Ali gave a price per kg (no price is
  ever made up);
- today's meals against Ali's goal (calories, protein), in his own day (Africa/Cairo).
"""
from __future__ import annotations

import json
import os
import sys
import uuid
from datetime import datetime, timezone
from zoneinfo import ZoneInfo

HERE = os.path.dirname(os.path.abspath(__file__))
TZ = ZoneInfo("Africa/Cairo")
with open(os.path.join(HERE, "foods.json"), encoding="utf-8") as _f:
    TABLE = json.load(_f)
FOODS = {f["id"]: f for f in TABLE["foods"]}
DAYS = ["Sat", "Sun", "Mon", "Tue", "Wed", "Thu", "Fri"]  # Egypt's week starts Saturday


def r1(x: float) -> float:
    return round(x + 1e-9, 1)


def item_problems(it, where: str) -> list[str]:
    if not isinstance(it, dict) or it.get("food") not in FOODS:
        return [f"{where}: unknown food {it.get('food') if isinstance(it, dict) else it!r} (use an id from the table)"]
    g = it.get("grams")
    if not isinstance(g, (int, float)) or isinstance(g, bool) or not 1 <= g <= 2000:
        return [f"{where}: grams 1–2000"]
    return []


def kcal(it) -> float:
    return it["grams"] * FOODS[it["food"]]["kcal"] / 100


def protein(it) -> float:
    return it["grams"] * FOODS[it["food"]]["protein"] / 100


def plan_problems(plan) -> list[str]:
    if not isinstance(plan, dict) or not isinstance(plan.get("days"), list) or not 1 <= len(plan["days"]) <= 7:
        return ["a plan has 1–7 days"]
    p = []
    for d, day in enumerate(plan["days"], 1):
        if not isinstance(day, dict) or not isinstance(day.get("meals"), list) or not day["meals"]:
            p.append(f"day {d}: needs meals")
            continue
        for m, meal in enumerate(day["meals"], 1):
            if not isinstance(meal, dict) or not str(meal.get("name", "")).strip() or not isinstance(meal.get("items"), list) or not meal["items"]:
                p.append(f"day {d} meal {m}: needs a name and items")
                continue
            for i, it in enumerate(meal["items"], 1):
                p += item_problems(it, f"day {d} meal {m} item {i}")
    return p


def totals(plan) -> dict:
    """Per meal and per day (calories whole, protein to 0.1 g), worked out from the table."""
    days = []
    for day in plan["days"]:
        meals = [{"name": m["name"], "kcal": round(sum(kcal(i) for i in m["items"])), "protein": r1(sum(protein(i) for i in m["items"]))} for m in day["meals"]]
        days.append({"day": day.get("day", ""), "meals": meals, "kcal": round(sum(kcal(i) for m in day["meals"] for i in m["items"])),
                     "protein": r1(sum(protein(i) for m in day["meals"] for i in m["items"]))})
    return {"days": days}


def shopping(plan, prices: dict) -> dict:
    grams: dict[str, float] = {}
    for day in plan["days"]:
        for m in day["meals"]:
            for i in m["items"]:
                grams[i["food"]] = grams.get(i["food"], 0) + i["grams"]
    rows = []
    for f, g in sorted(grams.items(), key=lambda x: FOODS[x[0]]["name"]):
        p = prices.get(f)
        rows.append({"food": f, "name": FOODS[f]["name"], "ar": FOODS[f]["ar"], "grams": round(g), "egp": round(p * g / 1000, 2) if p else None})
    priced = [x["egp"] for x in rows if x["egp"] is not None]
    return {"rows": rows, "egp": round(sum(priced), 2), "priced": len(priced), "unpriced": len(rows) - len(priced)}


def match(names: list) -> list[str]:
    """Words the vision model saw → foods in the table (English or Arabic name, one or many)."""
    out = []
    for n in names if isinstance(names, list) else []:
        k = str(n).strip().lower()
        for f in FOODS.values():
            words = {f["id"], f["name"].lower().split(",")[0].split(" (")[0], f["ar"]}
            singular = {k, k[:-1] if k.endswith("s") else k, k[:-2] if k.endswith("es") else k}  # eggs, tomatoes
            if singular & words or (len(k) > 3 and k in f["name"].lower()):
                if f["id"] not in out:
                    out.append(f["id"])
                break
    return out


def load(path):
    try:
        with open(path, encoding="utf-8") as f:
            return {"plan": None, "prices": {}, "log": [], "goal": {"kcal": 2200, "protein": 100}, **json.load(f)}
    except (OSError, ValueError):
        return {"plan": None, "prices": {}, "log": [], "goal": {"kcal": 2200, "protein": 100}}


def save(path, st):
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    with open(path + ".new", "w", encoding="utf-8") as f:
        json.dump(st, f, ensure_ascii=False)
    os.replace(path + ".new", path)


def day_of(t: str) -> str:
    return datetime.fromisoformat(t).astimezone(TZ).date().isoformat()


def handle(req: dict) -> dict:
    now = datetime.fromisoformat(req["now"]) if req.get("now") else datetime.now(timezone.utc)
    cmd = req.get("cmd")
    if cmd == "foods":
        return {"foods": TABLE["foods"], "source": TABLE["source"]}
    if cmd == "check_plan":
        p = plan_problems(req.get("plan"))
        return {"problems": p, **({} if p else totals(req["plan"]))}
    if cmd == "match":
        return {"foods": match(req.get("names"))}
    st = load(req["file"])
    if cmd == "save_plan":
        p = plan_problems(req.get("plan"))
        if p:
            return {"problems": p}
        st["plan"] = req["plan"]
    elif cmd == "price":
        f, v = req.get("food"), req.get("egp_per_kg")
        if f not in FOODS or (v is not None and (not isinstance(v, (int, float)) or not 0 < v < 100_000)):
            return {"refused": "bad_price"}
        if v is None:
            st["prices"].pop(f, None)
        else:
            st["prices"][f] = v
    elif cmd == "log":
        items = req.get("items") or []
        p = [x for i, it in enumerate(items, 1) for x in item_problems(it, f"item {i}")]
        if p or not items:
            return {"problems": p or ["nothing to log"]}
        for it in items:
            st["log"].append({"id": uuid.uuid4().hex[:8], "food": it["food"], "grams": it["grams"], "meal": str(req.get("meal") or "Meal")[:40], "at": now.isoformat()})
    elif cmd == "unlog":
        st["log"] = [x for x in st["log"] if x["id"] != req.get("id")]
    elif cmd == "goal":
        k, pr = req.get("kcal"), req.get("protein")
        if not (isinstance(k, int) and 800 <= k <= 6000 and isinstance(pr, int) and 10 <= pr <= 400):
            return {"refused": "bad_goal"}
        st["goal"] = {"kcal": k, "protein": pr}
    elif cmd != "view":
        return {"refused": "bad_cmd"}
    save(req["file"], st)
    today = now.astimezone(TZ).date().isoformat()
    eaten = [x for x in st["log"] if day_of(x["at"]) == today]
    out = {"goal": st["goal"], "prices": st["prices"], "plan": st["plan"],
           "today": {"date": today, "items": [{**x, "name": FOODS[x["food"]]["name"], "kcal": round(kcal(x)), "protein": r1(protein(x))} for x in eaten],
                     "kcal": round(sum(kcal(x) for x in eaten)), "protein": r1(sum(protein(x) for x in eaten))}}
    if st["plan"]:
        out["totals"] = totals(st["plan"])
        out["shopping"] = shopping(st["plan"], st["prices"])
    return out


def run(req: dict) -> dict:
    try:
        out = handle(req)
    except (KeyError, ValueError, TypeError) as e:
        return {"ok": False, "refused": f"bad_request: {e}"}
    return {"ok": False, "refused": out["refused"]} if "refused" in out else {"ok": True, "out": out}


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    print(json.dumps(run(json.loads(sys.stdin.buffer.read().decode("utf-8"))), ensure_ascii=False))
