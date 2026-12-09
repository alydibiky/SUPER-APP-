"""Windows file names ignore capital letters. "Wizard.tsx" next to "wizard.ts" made the import "./Wizard" open the
wrong file and the Windows installer build failed (run 48352972571, 2026-12-09). No two files in the repository may
clash that way: the same name in another case, or (two files) the same name without the extension, which is what an
import names. "index.ts" next to "index.html", or a "mockups" folder next to "MOCKUPS.md", is fine."""
import os
import pathlib
import subprocess
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent


def clash(a: str, b: str, both_files: bool = True) -> bool:
    if a == b:
        return False
    if a.lower() == b.lower():
        return True
    sa, sb = os.path.splitext(a)[0], os.path.splitext(b)[0]
    return both_files and sa.lower() == sb.lower() and sa != sb


def clashes(paths: list) -> list:
    """`paths`: the repository's files (as git lists them). Folders are worked out from them."""
    files, dirs = {}, {}
    for p in paths:
        parts = p.split("/")
        for i in range(len(parts) - 1):
            dirs.setdefault("/".join(parts[:i]), set()).add(parts[i])
        files.setdefault("/".join(parts[:-1]), set()).add(parts[-1])
    out = []
    for where in set(files) | set(dirs):
        f, d = sorted(files.get(where, ())), sorted(dirs.get(where, ()))
        names = [(n, True) for n in f] + [(n, False) for n in d]
        for i, (a, fa) in enumerate(names):
            for b, fb in names[i + 1:]:
                if clash(a, b, fa and fb):
                    out.append(f"{where}/{a} <-> {b}")
    return sorted(out)


class FileNames(unittest.TestCase):
    def test_the_rule(self):
        self.assertEqual([clash("Wizard.tsx", "wizard.ts"), clash("Palette.tsx", "palette.ts"), clash("README.md", "readme.md")], [True] * 3)
        self.assertEqual([clash("index.ts", "index.html"), clash("wizardData.ts", "Wizard.tsx"), clash("a.ts", "a.ts"),
                          clash("MOCKUPS.md", "mockups", False)], [False] * 4)
        self.assertTrue(clash("Docs", "docs", False))  # two folders, one name: Windows can hold only one
        self.assertEqual(clashes(["src/Wizard.tsx", "src/wizard.ts", "src/b.ts", "Src/c.ts"]),
                         ["/Src <-> src", "src/Wizard.tsx <-> wizard.ts"])

    def test_no_two_files_differ_only_in_case(self):
        listed = subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.split("\n")
        self.assertEqual(clashes([p for p in listed if p]), [])


if __name__ == "__main__":
    unittest.main()
