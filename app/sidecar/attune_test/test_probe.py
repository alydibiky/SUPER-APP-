"""Tests for the auto-tester probe. A generator writes random plain-words scripts (many phrasings, English + Egyptian
Arabic, HARD noise) for the sample app, works out on its own what each step must give, and checks the probe's report:
every step's pass / fail / not run, and for each value check the expected and the shown value.
  python3 test_probe.py                          -> unit tests (2,500 cases)
  PROBE_N=10000 PROBE_SEED=20261209 python3 test_probe.py Gen.test_cases   -> the full run (held-out: another seed)
"""
import os
import random
import sys
import types
import unittest
from decimal import Decimal

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe  # noqa: E402
from sample_app import SampleApp, money  # noqa: E402

AR_DIG = str.maketrans("0123456789,.", "٠١٢٣٤٥٦٧٨٩٬٫")
TITLES = ["Buy safety shoes", "Call Delta Steel", "Renew insurance", "Pay rent", "Send site report", "Fix crane hook", "Order diesel"]
BUGS = ["", "", "", "", "adds_tenth", "no_update", "task_lost", "no_save"]

OPEN = ["open {x}", "Open the {x} screen", "go to {x}", "افتح {x}", "روح على {x}"]
TAP = ["tap {x}", "press {x}", "click {x}", "tap on {x}", "tap the {x} button", "اضغط {x}", "دوس على {x}"]
TYPE = ["type {x}", "enter {x}", "write {x}", "type \"{x}\"", "اكتب {x}"]
TYPE_IN = ["type {x} in the amount box", "enter {x} into amount"]
CHECK = ["check the total says {x}", "check total is {x}", "make sure the total shows {x}", "the total should be {x}",
         "verify the total equals {x}", "اتأكد إن الـ total بيقول {x}"]
SHOWS = ["check the screen shows {x}", "make sure {x} is on the screen", "check the page has {x}", "اتأكد إن الـ screen فيها {x}"]
BACK = ["go back", "back", "press back", "ارجع"]
SEPS = [", ", "\n", ", then ", " then ", ". ", "، ", ";\n", "\r\n"]
CUT = ["check the tot", "tap", "type", "check the total sa", "اضغط"]


def noise(r, s, flags):
    if r.random() < .12:
        s = s.replace(" ", "  ", 1); flags.add("spaces")
    if r.random() < .08:
        s = s.upper() if s.isascii() else s; flags.add("case")
    if r.random() < .08 and "ضغط" in s:
        s = s.replace("ضغط", "ضـغط"); flags.add("tatweel")
    if r.random() < .07:
        s = s + r.choice([" ✅", "!", " 👍", "."]); flags.add("emoji")
    if r.random() < .06:
        s = "‏" + s + "‎"; flags.add("marks")
    return s


def amount_words(r, d, flags):
    """How a number is written in the script: 1,250 · 1250 · 1,250 EGP · Arabic digits · 1250.00."""
    base = money(d)
    k = r.randrange(6)
    flags.add(f"num{k}")
    return [base, base.replace(",", ""), base + " EGP", base.translate(AR_DIG), f"{d:.2f}", "‎" + base + "‎"][k]


def make(r):
    """One random script + what the report must say for every step."""
    bug, total = r.choice(BUGS), Decimal(r.choice([r.randrange(0, 60000), r.randrange(0, 4000) + Decimal(r.choice([25, 50, 75])) / 100]))
    flags, picks, lines, want = set(), [], [], []   # want: (ok, expected_number or None, shown_number or None)
    start, shown, stopped, tasks = total, total, False, []

    def add(table, x, ok=True, exp=None, got=None):
        nonlocal stopped
        i = r.randrange(len(table)); picks.append(i)
        lines.append(noise(r, table[i].format(x=x), flags))
        want.append(None if stopped else (ok, exp, got))
        if ok is False and table not in (CHECK, SHOWS):
            stopped = True
    flows = [r.choice("bt") for _ in range(r.randint(1, 4))]
    for f in flows:
        if f == "b":
            a = Decimal(r.choice([r.randint(1, 20000), r.randint(1, 900) + Decimal(r.choice([5, 25, 50])) / 100]))
            add(OPEN, "Budgets"); add(TAP, "Add")
            if r.random() < .3:
                add(TYPE_IN, str(a) if r.random() < .7 else str(a).translate(AR_DIG))
            else:
                add(TYPE, str(a) if r.random() < .7 else str(a).translate(AR_DIG))
            add(TAP, "Save", ok=bug != "no_save")
            total += a
            shown += {"adds_tenth": a / 10, "no_update": 0}.get(bug, a)
            add(CHECK, amount_words(r, total, flags), ok=shown == total, exp=total, got=shown)
            add(BACK, "")
        else:
            t = r.choice(TITLES)
            add(OPEN, "Tasks"); add(TAP, "Add task"); add(TYPE, t); add(TAP, "Save")
            if bug != "task_lost":
                tasks.append(t)
            add(SHOWS, t, ok=t in tasks)
            add(BACK, "")
    if r.random() < .06:
        flags.add("cut")
        lines.append(r.choice(CUT))
        want.append(None if stopped else (False, None, None))
    sep = r.randrange(len(SEPS))
    if SEPS[sep] in ("\n", "\r\n") and r.random() < .4:
        lines = [f"{i}. {x}" if r.random() < .5 else f"- {x}" for i, x in enumerate(lines, 1)]; flags.add("list")
    script = SEPS[sep].join(lines)
    return script, bug, start, want, (bug, tuple(flows), sep, frozenset(flags), len(set(picks)) > 3)


def run_cases(seed, n, mod=probe):
    r, bad, shapes = random.Random(seed), [], set()
    for case in range(n):
        script, bug, app_total, want, shape = make(r)
        shapes.add(shape)
        app = SampleApp(app_total, bug)
        try:
            rep = mod.run(script, app, out_dir="", package="org.example.budgets/.Main", sleep=lambda s: None)
        except Exception as e:  # a crash is a wrong answer too
            bad.append((case, f"crashed: {e!r}", script))
            continue
        got = rep.results
        problem = None
        if len(got) != len(want):
            problem = f"{len(got)} steps in the report, {len(want)} in the script"
        else:
            for res, w in zip(got, want):
                if w is None:
                    if res.ok is not None:
                        problem = f"step {res.n} should be 'not run'"; break
                    continue
                ok, exp, shown = w
                if res.ok is not ok:
                    problem = f"step {res.n} “{res.said}”: report {res.ok}, truth {ok} ({res.detail})"; break
                if exp is not None and (probe.number(res.expected) != exp or probe.number(res.got) != Decimal(money(shown).replace(",", ""))):  # the screen shows 2 decimals
                    problem = f"step {res.n}: expected/got {res.expected!r}/{res.got!r}, truth {exp}/{shown}"; break
            if problem is None and rep.passed != all(w and w[0] for w in want):
                problem = "overall pass/fail wrong"
            if problem is None and len(app.shots) != len([w for w in want if w is not None]):
                problem = "a screenshot is missing"
        if problem:
            bad.append((case, problem, script))
    return bad, shapes


def mutant(old, new):
    with open(os.path.join(HERE, "probe.py"), encoding="utf-8") as f:
        src = f.read()
    assert old in src, old
    m = types.ModuleType("probe_mutant")
    sys.modules["probe_mutant"] = m
    exec(compile(src.replace(old, new, 1), "probe_mutant", "exec"), m.__dict__)
    return m


class Gen(unittest.TestCase):
    def test_cases(self):
        n = int(os.environ.get("PROBE_N", 2500))
        bad, shapes = run_cases(int(os.environ.get("PROBE_SEED", 20261209)), n)
        print(f"\n{n} cases: {len(bad)} wrong, {len(shapes)} different shapes ({100 * len(shapes) / n:.0f} %)")
        for b in bad[:5]:
            print(b)
        self.assertEqual(bad, [])
        self.assertGreaterEqual(len(shapes) / n, .6)

    def test_broken_versions_are_caught(self):
        broken = {
            "numbers compared as words": ("r.ok = (want == have) if want is not None else", "r.ok = key(st.b) == key(r.got) if False else"),
            "Arabic digits not read": (".translate(_DIGITS)", ""),
            "keeps going after a missing button": ("could not find “{st.a}” on the screen (saw {_show(ns)})\", True", "could not find “{st.a}” on the screen (saw {_show(ns)})\", False"),
            "guesses unclear steps": ('r.ok, r.detail, stop = False, "not understood', 'r.ok, r.detail, stop = True, "not understood'),
        }
        for name, (old, new) in broken.items():
            bad, _ = run_cases(777, 400, mutant(old, new))
            self.assertTrue(bad, f"the tests did not catch: {name}")


class Parts(unittest.TestCase):
    def test_example_from_the_task(self):
        app = SampleApp(Decimal(1000))
        rep = probe.run("open Budgets, tap Add, type 250, tap Save, check the total says 1,250", app, out_dir="", package="x")
        self.assertTrue(rep.passed)
        self.assertEqual([s.kind for s in probe.parse("open Budgets, tap Add, type 250, check the total says 1,250")],
                         ["open", "tap", "type", "check"])

    def test_bug_report_says_where_it_differed(self):
        app = SampleApp(Decimal(1000), bug="adds_tenth")
        rep = probe.run("open Budgets\ntap Add\ntype 250\ntap Save\ncheck the total says 1,250", app, out_dir="", package="x")
        md = rep.markdown()
        self.assertFalse(rep.passed)
        self.assertIn("Step 5 “check the total says 1,250”: expected **1,250**, the screen said **Total: 1,025 EGP**", md)
        self.assertIn("step05_check_the_total", md)

    def test_missing_button_stops_the_rest(self):
        rep = probe.run("open Budgets, tap Add, type 5, tap Save, check the total says 5", SampleApp(0, "no_save"), out_dir="")
        self.assertEqual([r.ok for r in rep.results], [True, True, True, False, None])
        self.assertIn("could not find “Save”", rep.results[3].detail)

    def test_adb_commands(self):
        calls = []
        dev = probe.AdbDevice("emulator-5554", run=lambda a: calls.append(a) or b"<hierarchy/>")
        dev.tap(540, 1200); dev.text("Buy shoes & co"); dev.back(); dev.start("org.example.budgets/.Main"); dev.dump()
        self.assertEqual(calls[0], ["adb", "-s", "emulator-5554", "shell", "input", "tap", "540", "1200"])
        self.assertEqual(calls[1][-1], "Buy%sshoes%s\\&%sco")
        self.assertEqual(calls[2][-2:], ["keyevent", "4"])
        self.assertEqual(calls[4][-3:], ["uiautomator", "dump", "/sdcard/superapp_ui.xml"])
        with self.assertRaises(ValueError):
            dev.text("اشتري جزمة")

    def test_screenshot_files_and_report_files(self):
        import tempfile
        d = tempfile.mkdtemp()
        dev = probe.AdbDevice(run=lambda a: b"\x89PNG\r\n\x1a\n" if "screencap" in a else
                              SampleApp().dump().encode() if "cat" in a else b"")
        rep = probe.run("tap Budgets, screenshot", dev, out_dir=d)
        self.assertEqual(sorted(os.listdir(d)), ["step01_tap_budgets.png", "step02_screenshot.png"])
        self.assertIn('"passed": true', rep.to_json())


if __name__ == "__main__":
    unittest.main(verbosity=1)
