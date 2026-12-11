"""Food helper (food_app.py) against a separate model written here. 2,500 random week plans a run (FOOD_FULL=1:
10,000 + held-out) with HARD breaks (an unknown food, 0 g, 2,001 g, grams as text, a meal with no items, 8 days):
accepted exactly when the model says so; each day's calories and protein and the shopping list equal the model's;
money only for priced foods. Today's log against the goal across Cairo midnight. A table check: every food has
kcal 0–900 and protein ≤ 40 g per 100 g, and protein's own calories never exceed the food's.
  python3 -I test_food_app.py
"""
import json, os, random, sys, tempfile, unittest
from datetime import datetime, timedelta, timezone
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import food_app as F  # noqa: E402

with open(os.path.join(HERE, "foods.json"), encoding="utf-8") as f:
    T = {x["id"]: x for x in json.load(f)["foods"]}


def make(r, hard):
    plan = {"days": []}
    for d in range(r.randint(1, 7)):
        meals = []
        for m in range(r.randint(1, 4)):
            meals.append({"name": r.choice(["Breakfast", "Lunch", "Dinner", "Snack", "فطار"]),
                          "items": [{"food": r.choice(list(T)), "grams": r.choice([r.randint(1, 2000), r.randint(30, 400)])} for _ in range(r.randint(1, 5))]})
        plan["days"].append({"day": F.DAYS[d], "meals": meals})
    broke = ""
    if hard and r.random() < 0.5:
        broke = r.choice(["unknown", "zero", "big", "text", "nomeal", "eight", "noname"])
        it = r.choice(r.choice(plan["days"])["meals"])["items"]
        if broke == "unknown": it[0]["food"] = "pizza"
        elif broke == "zero": it[0]["grams"] = 0
        elif broke == "big": it[0]["grams"] = 2001
        elif broke == "text": it[0]["grams"] = "100"
        elif broke == "nomeal": plan["days"][0]["meals"][0]["items"] = []
        elif broke == "noname": plan["days"][0]["meals"][0]["name"] = "  "
        else: plan["days"] = plan["days"] * 8
    return plan, broke


def model(plan, prices):
    days = [{"kcal": round(sum(i["grams"] * T[i["food"]]["kcal"] / 100 for m in d["meals"] for i in m["items"])),
             "protein": round(sum(i["grams"] * T[i["food"]]["protein"] / 100 for m in d["meals"] for i in m["items"]) + 1e-9, 1)} for d in plan["days"]]
    g = {}
    for d in plan["days"]:
        for m in d["meals"]:
            for i in m["items"]:
                g[i["food"]] = g.get(i["food"], 0) + i["grams"]
    # the total is the sum of the rows as shown (each row rounded to the piastre) — what Ali can add up himself
    money = round(sum(round(prices[f] * v / 1000, 2) for f, v in g.items() if f in prices), 2)
    return days, {f: round(v) for f, v in g.items()}, money


def run(seed, n):
    bad, first, shapes = 0, "", set()
    for s in range(seed, seed + n):
        r = random.Random(s)
        plan, broke = make(r, s % 2 == 0)
        p = F.plan_problems(plan)
        if bool(p) != bool(broke):
            bad += 1; first = first or f"seed {s}: broke={broke} problems={p}"; continue
        if not broke:
            prices = {f: r.choice([30, 45.5, 120, 260]) for f in r.sample(list(T), 8)}
            days, grams, money = model(plan, prices)
            got = F.totals(plan)["days"]; sh = F.shopping(plan, prices)
            if [{"kcal": x["kcal"], "protein": x["protein"]} for x in got] != days or {x["food"]: x["grams"] for x in sh["rows"]} != grams or sh["egp"] != money:
                bad += 1; first = first or f"seed {s}: totals differ"
            if sh["priced"] + sh["unpriced"] != len(grams):
                bad += 1; first = first or f"seed {s}: priced count"
        shapes.add((len(plan["days"]), broke, tuple(len(d["meals"]) for d in plan["days"]), sum(len(m["items"]) for d in plan["days"] for m in d["meals"])))
    return bad, first, len(shapes) / n * 100


class Food(unittest.TestCase):
    def test_table_is_sane(self):
        for f in T.values():
            self.assertTrue(0 <= f["kcal"] <= 900 and 0 <= f["protein"] <= 40, f)
            self.assertLessEqual(f["protein"] * 4, f["kcal"] + 1, f)  # protein alone can't have more calories than the food

    def test_2500_plans(self):
        bad, first, share = run(1 + int(datetime.now().timestamp()) % 10_000 * 2_500, 2_500)
        self.assertEqual(bad, 0, first); self.assertGreaterEqual(share, 60)

    def test_full_and_held_out(self):
        if not os.environ.get("FOOD_FULL"):
            self.skipTest("FOOD_FULL=1")
        for seed, name in ((1, "full"), (66_000_001, "held-out")):
            bad, first, share = run(seed, 10_000)
            print(f"food {name}: {10_000 - bad}/10000 right, {share:.1f}% different")
            self.assertEqual(bad, 0, first)

    def test_today_and_goal_across_midnight(self):
        f = os.path.join(tempfile.mkdtemp(), "food.json")
        late = "2026-12-11T21:30:00+00:00"   # 23:30 in Cairo: still the 11th
        F.run({"file": f, "cmd": "log", "now": late, "meal": "Dinner", "items": [{"food": "egg", "grams": 100}]})
        nxt = "2026-12-11T22:30:00+00:00"    # 00:30 on the 12th in Cairo
        F.run({"file": f, "cmd": "log", "now": nxt, "meal": "Snack", "items": [{"food": "banana", "grams": 120}]})
        v = F.run({"file": f, "cmd": "view", "now": nxt})["out"]["today"]
        self.assertEqual((v["date"], v["kcal"], v["protein"]), ("2026-12-12", 107, 1.3))
        self.assertFalse(F.run({"file": f, "cmd": "log", "items": [{"food": "pizza", "grams": 100}]})["out"].get("problems") is None)
        self.assertFalse(F.run({"file": f, "cmd": "goal", "kcal": 100, "protein": 50})["ok"])
        self.assertEqual(F.run({"file": f, "cmd": "match", "names": ["Eggs", "tomatoes", "بيض", "pizza"]})["out"]["foods"], ["egg", "tomato"])

    def test_a_broken_total_is_caught(self):
        real = F.kcal
        try:
            F.kcal = lambda it: it["grams"] * F.FOODS[it["food"]]["kcal"] / 1000
            self.assertGreater(run(1, 300)[0], 0)
        finally:
            F.kcal = real


if __name__ == "__main__":
    unittest.main()
