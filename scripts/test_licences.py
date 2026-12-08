"""Tests for scripts/licences.py (the About → Open-source licences list and the "safe for a commercial app" check).
Examples, then LIC_N random licence expressions (default 2,500; LIC_N=10000 for the full run; LIC_SEED for a held-out
set) written in every way packages write them: OR / AND / WITH, brackets, the old "A/B", extra spaces, "+" suffixes.
The test works the answer out from the expression's own tree, apart from the code's reader."""
import json
import os
import random
import shutil
import subprocess
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import licences  # noqa: E402

GOOD = ["MIT", "Apache-2.0", "BSD-3-Clause", "BSD-2-Clause", "ISC", "Zlib", "Unlicense", "MPL-2.0", "Unicode-3.0", "CC0-1.0", "BSL-1.0", "0BSD", "PSF-2.0", "OFL-1.1"]
BAD = ["GPL-3.0-only", "GPL-2.0-or-later", "AGPL-3.0", "LGPL-2.1-or-later", "SSPL-1.0", "CC-BY-NC-4.0", "BUSL-1.1", "Proprietary", "UNLICENSED", "WTFPL-ish"]


class Examples(unittest.TestCase):
    def test_examples(self):
        yes = ["MIT", "MIT OR Apache-2.0", "Apache-2.0/MIT", "(MIT OR Apache-2.0) AND Unicode-3.0", "Apache-2.0 WITH LLVM-exception",
               "MIT OR Apache-2.0 OR LGPL-2.1-or-later", "MIT OR GPL-3.0-only", "  MIT  OR  Apache-2.0 ", "Apache-2.0+"]
        no = ["", "GPL-3.0-only", "MIT AND GPL-3.0-only", "AGPL-3.0", "LGPL-2.1-or-later", "UNLICENSED", "MIT OR", "(MIT", "MIT)",
              "BSD-3-Clause, Apache-2.0, dependency licenses", "MIT AND (GPL-2.0-only OR AGPL-3.0)", "file:LICENSE"]
        for e in yes:
            self.assertTrue(licences.safe(e), e)
        for e in no:
            self.assertFalse(licences.safe(e), e)


def make(r, depth=0):
    """A random licence expression as a tree: (text, safe)."""
    if depth > 2 or r.random() < (0.15 if depth == 0 else 0.45):
        good = r.random() < 0.75
        name = r.choice(GOOD if good else BAD)
        if good and r.random() < 0.08:
            name += "+"
        if r.random() < 0.1:
            name += " WITH " + r.choice(["LLVM-exception", "Classpath-exception-2.0"])
        return name, good
    op = r.choice(["OR", "AND"])
    kids = [make(r, depth + 1) for _ in range(r.randint(2, 3))]
    sep = f" {op} " if op == "AND" or r.random() < 0.8 else "/"
    if sep == "/" and any(" " in k[0] for k in kids):
        sep = " OR "
    # a sub-expression inside another is always in brackets. Packages write the old "A/B" only on its own
    # ("MIT/Apache-2.0"); an unbracketed "A/B AND C" was an unrealistic case in the first version of this generator
    # (14 "wrong" of 2,500): fixed here, in the generator, and said openly
    text = sep.join(f"({k[0]})" if (" " in k[0] or "/" in k[0]) else k[0] for k in kids)
    val = any(k[1] for k in kids) if op == "OR" else all(k[1] for k in kids)
    return text, val


class Generator(unittest.TestCase):
    def test_random_expressions(self):
        n = int(os.environ.get("LIC_N", 2500))
        seed = int(os.environ.get("LIC_SEED", 1357))
        r = random.Random(seed)
        wrong, shapes = [], set()
        for _ in range(n):
            text, want = make(r)
            if r.random() < 0.3:
                text = text.replace(" ", r.choice(["  ", " \t", " "]))
            got = licences.safe(text)
            if got != want:
                wrong.append((text, got, want))
            # the shape: brackets, operators, which names are safe or not, "+" and WITH, and the spacing used
            cls = lambda t: t if t in ("(", ")", "OR", "AND", "WITH") else ("g" if t.rstrip("+") in GOOD else "b" if t in BAD else "e") + ("+" if t.endswith("+") else "")
            shapes.add(" ".join(cls(t) for t in licences._tokens(text)) + ("/" if "/" in text else "") + ("~" if "  " in text or "\t" in text else ""))
        print(f"licence expressions: {n} cases, seed {seed}: {len(wrong)} wrong, {len(shapes)} shapes ({100 * len(shapes) // n} %)")
        self.assertEqual(wrong[:5], [])
        self.assertGreaterEqual(len(shapes) / n, 0.6)


class SavedList(unittest.TestCase):
    """The list the app shows: every part safe, every part with its text, nothing pointing at a missing text."""
    def test_saved_list(self):
        doc = json.loads(licences.OUT.read_text("utf-8"))
        self.assertGreater(len(doc["parts"]), 400)
        self.assertEqual(licences.problems(doc), [])
        for p in doc["parts"]:
            self.assertTrue(p["texts"], p["name"])
            for t in p["texts"]:
                self.assertIn(t, doc["texts"])
        names = {(p["kind"], p["name"]) for p in doc["parts"]}
        for must in [("rust", "tauri"), ("screen", "react"), ("python", "sympy"), ("python", "pypdfium2"), ("engine", "llama.cpp"), ("rust", "tauri-plugin-global-shortcut")]:
            self.assertIn(must, names)

    @unittest.skipUnless(shutil.which("cargo") and shutil.which("npm"), "needs cargo and npm")
    def test_up_to_date(self):
        r = subprocess.run([sys.executable, str(Path(__file__).parent / "licences.py"), "--check"], capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)


if __name__ == "__main__":
    unittest.main()
