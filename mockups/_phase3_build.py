"""Builds the Phase 3 options pages (helper Tasks 33 and 35) in the agreed look, reusing the page maker of
_phase56_build.py (same CSS, checkbox + note per option, sticky "Copy my picks" bar with a select-the-text fallback,
picks in localStorage wrapped in try/catch, light + dark, English only).
  python3 mockups/_phase3_build.py      → writes attune_link_options.html and support_agent_options.html
Every number on the pages is worked out in _phase3_pages.py from its parts and checked there with assert.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import _phase56_build as base  # noqa: E402  (page maker, win, phone, E)

win, phone, E, page = base.win, base.phone, base.E, base.page
SPECS = []
exec(open(os.path.join(HERE, "_phase3_pages.py"), encoding="utf-8").read())

if __name__ == "__main__":
    for spec in SPECS:
        with open(os.path.join(HERE, spec["file"]), "w", encoding="utf-8") as f:
            f.write(page(spec))
        print("wrote", spec["file"])
