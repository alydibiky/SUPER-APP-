"""The public build copy must be exact: same bytes, nothing missing, no notes, nothing extra."""
import pathlib
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import build_copy as bc  # noqa: E402

NOTES = ["CLAUDE.md", "HANDOFF.md", "PLAN.md", "MOCKUPS.md", "docs/", "mockups/", "research_notes/", "reports/", "archive/"]


class BuildCopy(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.dest = pathlib.Path(cls.tmp.name)
        subprocess.run(["git", "init", "-q", str(cls.dest)], check=True)
        cls.n = bc.write(cls.dest)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_exact(self):
        self.assertEqual(bc.check(self.dest), [])
        self.assertEqual(self.n, len(bc.files()))
        listed = subprocess.run(["git", "ls-files", "-z", "--", *bc.KEEP], cwd=bc.ROOT, capture_output=True).stdout.split(b"\0")
        self.assertEqual(self.n, len([x for x in listed if x]))  # an independent count (git ls-files)

    def test_what_the_build_needs_is_there(self):
        for f in [".github/workflows/windows.yml", "app/desktop/src-tauri/Cargo.lock", "app/desktop/package-lock.json",
                  "app/engine/Cargo.lock", "app/tools/Cargo.lock", "app/sidecar/python-windows.lock.json",
                  "scripts/pack_python_windows.py", "app/desktop/src-tauri/tauri.windows.conf.json", ".gitignore"]:
            self.assertTrue((self.dest / f).is_file(), f)

    def test_no_notes(self):
        for n in NOTES:
            self.assertFalse((self.dest / n.rstrip("/")).exists(), n)
        top = sorted(p.name for p in self.dest.iterdir())
        self.assertEqual(top, [".git", ".github", ".gitignore", "README.md", "app", "scripts"])

    def test_catches_changes(self):
        f = self.dest / "app/engine/Cargo.toml"
        old = f.read_bytes()
        try:
            f.write_bytes(old + b"\n")
            self.assertIn("different: app/engine/Cargo.toml", bc.check(self.dest))
            f.unlink()
            self.assertIn("missing: app/engine/Cargo.toml", bc.check(self.dest))
        finally:
            f.write_bytes(old)
        (self.dest / "HANDOFF.md").write_text("x")
        try:
            self.assertIn("extra: HANDOFF.md", bc.check(self.dest))
        finally:
            (self.dest / "HANDOFF.md").unlink()
        self.assertEqual(bc.check(self.dest), [])

    def test_same_folder_fingerprints(self):
        """Committed in the copy, app/engine and app/tools get the same git ids as here (the build's skip rule)."""
        env = {"GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@t"}
        import os
        subprocess.run(["git", "add", "-A"], cwd=self.dest, check=True)
        subprocess.run(["git", "commit", "-qm", "t"], cwd=self.dest, check=True, env={**os.environ, **env})
        for d in ["app/engine", "app/tools", "app/desktop"]:
            here = subprocess.run(["git", "rev-parse", f"HEAD:{d}"], cwd=bc.ROOT, capture_output=True, text=True).stdout
            there = subprocess.run(["git", "rev-parse", f"HEAD:{d}"], cwd=self.dest, capture_output=True, text=True).stdout
            self.assertEqual(here, there, d)


if __name__ == "__main__":
    unittest.main()
