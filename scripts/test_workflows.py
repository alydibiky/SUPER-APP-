"""Every GitHub build file must be readable (found 2026-12-07: a step name holding ': ' made GitHub
reject windows.yml with no job started, unseen since the T1 change). Also keeps the minutes rule:
the Windows build runs on main or by hand only, never on every work-branch push."""
import pathlib
import unittest

import yaml

FLOWS = pathlib.Path(__file__).resolve().parent.parent / ".github" / "workflows"


class Workflows(unittest.TestCase):
    def test_every_file_reads(self):
        files = sorted(FLOWS.glob("*.yml"))
        self.assertTrue(files)
        for f in files:
            d = yaml.safe_load(f.read_text(encoding="utf-8"))
            self.assertIsInstance(d, dict, f.name)
            for job, spec in d["jobs"].items():
                for i, step in enumerate(spec.get("steps", [])):
                    self.assertIsInstance(step, dict, f"{f.name} {job} step {i}")
                    self.assertIsInstance(step.get("name", ""), str, f"{f.name} {job} step {i}: name")

    def test_windows_runs_only_on_main_or_by_hand(self):
        d = yaml.safe_load((FLOWS / "windows.yml").read_text(encoding="utf-8"))
        on = d[True]  # YAML reads the key `on` as true
        self.assertEqual(on["push"]["branches"], ["main"])
        self.assertIn("workflow_dispatch", on)


if __name__ == "__main__":
    unittest.main()
