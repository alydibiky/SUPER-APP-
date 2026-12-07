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
        """Added 2026-12-07 to save build minutes: work branches skip the engine + tools tests only while those
        folders have exactly the fingerprints that passed on Windows; main always runs them. Fingerprints, not
        commit ids, so the same file works in the private repo and in the public build copy."""
        import subprocess
        d = yaml.safe_load((FLOWS / "windows.yml").read_text(encoding="utf-8"))
        for k in ("ENGINE_PASSED", "TOOLS_PASSED"):
            self.assertRegex(d["env"][k], r"^[0-9a-f]{40}$", k)
        root = FLOWS.parent.parent
        here = subprocess.run(["git", "rev-parse", "--is-inside-work-tree"], cwd=root, capture_output=True).returncode == 0
        if here:  # each fingerprint must be a real folder version (git cat-file: is it a tree?)
            for k in ("ENGINE_PASSED", "TOOLS_PASSED"):
                t = subprocess.run(["git", "cat-file", "-t", d["env"][k]], cwd=root, capture_output=True, text=True).stdout.strip()
                self.assertEqual(t, "tree", f"{k} is not a folder version in this repo")
        steps = d["jobs"]["windows"]["steps"]
        by = {s.get("name", s.get("uses", "")): s for s in steps}
        decide = by["Skip tests already passed on Windows? (work branches only)"]["run"]
        self.assertIn('-ne "main"', decide)
        self.assertIn("git rev-parse HEAD:app/engine", decide)
        self.assertIn("git rev-parse HEAD:app/tools", decide)
        self.assertIn("($engine -eq $env:ENGINE_PASSED) -and ($tools -eq $env:TOOLS_PASSED)", decide)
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
