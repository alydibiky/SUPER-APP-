"""The measuring script itself is checked: word errors and "bad clips" (30 % or more words wrong), Task 16."""
from __future__ import annotations

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import asr_eval as A  # noqa: E402


class BadClips(unittest.TestCase):
    def measure(self, rows, hyp):
        d = tempfile.mkdtemp()
        tsv = os.path.join(d, "t.tsv")
        with open(tsv, "w", encoding="utf-8") as f:
            f.writelines(f"{i}\t{name}\t{ref}\n" for i, (name, ref) in enumerate(rows))
        old = A.engine
        A.engine = lambda spec: (lambda p: hyp[os.path.basename(p)])
        try:
            return A.run("x", tsv, d, len(rows))
        finally:
            A.engine = old

    def test_counts_and_rate(self):
        r = self.measure([("a.wav", "واحد اتنين تلاتة اربعة خمسة ستة سبعة تمانية تسعة عشرة"), ("b.wav", "الونش جاهز")],
                         {"a.wav": "واحد اتنين تلاتة اربعة خمسة ستة سبعة تمانية تسعة عشر", "b.wav": "الونش"})
        self.assertEqual((r["bad_clips"], r["wer"]), (1, 16.67))  # 1 of 10 is fine, 1 of 2 is bad; 2 of 12 words

    def test_exactly_30_percent_is_bad_and_29_is_not(self):
        ten = "a b c d e f g h i j"
        r = self.measure([("x.wav", ten), ("y.wav", ten)], {"x.wav": "a b c d e f g z z z", "y.wav": "a b c d e f g h z z"})
        self.assertEqual(r["bad_clips"], 1)  # 3 of 10 counts, 2 of 10 doesn't

    def test_engine_label_is_not_a_word(self):
        r = self.measure([("a.wav", "الونش جاهز")], {"a.wav": "[EG] الونش جاهز"})
        self.assertEqual((r["wer"], r["bad_clips"]), (0.0, 0))


if __name__ == "__main__":
    unittest.main()
