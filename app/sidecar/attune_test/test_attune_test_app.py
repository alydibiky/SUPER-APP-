"""The app's runner (QA2): line by line, the ask before a marked step (yes does it, no skips it), parse, bad requests."""
import json
import os
import subprocess
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, "attune_test_app.py")
SCRIPT = ("open Budgets, tap Add, type 250, tap Save, check the total says 1,250, go back, open Tasks, tap Add task, "
          "type Buy safety shoes, tap Save, check the screen shows Buy safety shoes")


def call(req, answers=()):
    p = subprocess.run([sys.executable, "-X", "utf8", "-I", APP], input="\n".join([json.dumps(req)] + list(answers)) + "\n",
                       capture_output=True, text=True, timeout=60)
    return [json.loads(x) for x in p.stdout.splitlines() if x.strip()]


class Runner(unittest.TestCase):
    def test_the_approved_example(self):
        out = call({"op": "run", "script": SCRIPT, "device": "sample:adds_tenth", "ask": [4]}, ["yes"])
        steps = [x["step"] for x in out if "step" in x]
        self.assertEqual([x["ask"] for x in out if "ask" in x], [4])
        self.assertEqual(len(steps), 11)
        self.assertEqual(sum(1 for s in steps if s["ok"]), 10)
        self.assertEqual((steps[4]["expected"], steps[4]["got"]), ("1,250", "Total: 1,025 EGP"))
        self.assertFalse(out[-1]["out"]["passed"])
        self.assertIn("**FAILED**: 10 of 11 steps passed.", out[-1]["out"]["markdown"])

    def test_no_skips_the_step(self):
        out = call({"op": "run", "script": "open Budgets, tap Add, type 250, tap Save, check the total says 1,250", "device": "sample:", "ask": [4]}, ["no"])
        steps = [x["step"] for x in out if "step" in x]
        self.assertEqual(steps[3]["detail"], "skipped by you")
        self.assertIsNone(steps[3]["ok"])
        self.assertFalse(steps[4]["ok"], "Save was skipped: still on the Add screen, so no total to read")
        self.assertIn("could not find", steps[4]["detail"])

    def test_parse_and_bad(self):
        out = call({"op": "parse", "script": "افتح Budgets\nاضغط Add\nاكتب ٢٥٠\nاتأكد إن الـ total بيقول ١٬٢٥٠"})
        kinds = [s["kind"] for s in out[0]["out"]["steps"]]
        self.assertEqual(kinds, ["open", "tap", "type", "check"])
        self.assertEqual(out[0]["out"]["steps"][2]["a"], "250")
        self.assertEqual(call({"op": "nope"})[0]["refused"], "bad_op")


if __name__ == "__main__":
    unittest.main()
