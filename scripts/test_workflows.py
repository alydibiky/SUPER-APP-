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

    def test_skips_only_what_passed_and_never_on_main(self):
        """Added 2026-12-07 to save Ali's minutes: work branches skip the engine + tools tests only while
        that code is unchanged since a commit that really passed on Windows; main always runs them."""
        import subprocess
        d = yaml.safe_load((FLOWS / "windows.yml").read_text(encoding="utf-8"))
        sha = d["env"]["PASSED_ON_WINDOWS"]
        ok = subprocess.run(["git", "cat-file", "-e", f"{sha}^{{commit}}"], cwd=FLOWS.parent.parent, capture_output=True)
        self.assertEqual(ok.returncode, 0, f"PASSED_ON_WINDOWS {sha} is not a commit")
        steps = d["jobs"]["windows"]["steps"]
        by = {s.get("name", s.get("uses", "")): s for s in steps}
        self.assertEqual(steps[0].get("with", {}).get("fetch-depth"), 0)
        decide = by["Skip tests already passed on Windows? (work branches only)"]["run"]
        self.assertIn('-ne "main"', decide)
        self.assertIn("app/engine app/tools", decide)
        self.assertIn("$global:LASTEXITCODE = 0", decide)
        skipped = [s["name"] for s in steps if "if" in s]
        self.assertEqual(skipped, ["Engine tests (Windows, with the real llama-server)", "Tools tests (calculator, Windows)"])
        for s in steps:
            if "if" in s:
                self.assertEqual(s["if"], "steps.proven.outputs.skip != 'true'")

    def test_actions_locked_and_tests_use_packed_python(self):
        d = yaml.safe_load((FLOWS / "windows.yml").read_text(encoding="utf-8"))
        steps = d["jobs"]["windows"]["steps"]
        cache = [s for s in steps if s.get("uses", "").startswith("actions/cache@")]
        self.assertEqual(len(cache), 1)
        self.assertRegex(cache[0]["uses"], r"@[0-9a-f]{40}$")  # an exact commit, not a moving tag
        host = next(s for s in steps if s.get("name", "").startswith("App host tests"))["run"]
        self.assertIn("SUPERAPP_PYTHON = (Resolve-Path python/python.exe)", host)
        self.assertIn("cargo test --release", host)


if __name__ == "__main__":
    unittest.main()
