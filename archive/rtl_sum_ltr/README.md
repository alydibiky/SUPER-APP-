# Archived: forcing sums left to right on Arabic slides (2026-12-06)

What it did: on an Arabic (RTL) slide, a line like `1,200.000 × 5 أيام = 6,000.000` was given `rtl="0"`,
an LRM (U+200E) after each Arabic word, and no `lang`, so it would read left to right.

Why removed: LibreOffice ignored it when other RTL text was on the slide (a leading LRM did not help;
LRE…PDF garbled it). PowerPoint and LibreOffice disagreed, so the pictures could differ from the file.
Now sums on Arabic slides are plain right-to-left lines, the usual Arabic way; both read them the same.

To bring it back, put this into `design.py` (`Deck.text`) and call `is_sum(line)` where `rtl` is set:

```python
SUM = re.compile(r"[=×÷+*/]")
ARABIC_RUN = re.compile(r"[؀-ۿݐ-ݿﭐ-﷿ﹰ-﻿]+")

def is_sum(line: str) -> bool:
    return bool(SUM.search(line)) and sum(ch.isdigit() for ch in line) >= 2

# in Deck.text:
p._p.get_or_add_pPr().set("rtl", "0" if is_sum(line) else "1")
r.text = ARABIC_RUN.sub("\\g<0>\u200e", line) if self.rtl and is_sum(line) else line
if ARABIC.search(line) and not (self.rtl and is_sum(line)): rpr.set("lang", "ar-EG")
```
