# Art for designed documents (DS4)

- `lucide/`: 32 icons from **lucide-static 1.75.0** (ISC licence, `lucide/LICENSE`), copied unchanged.
- `crane/`: line drawings made for the Super App (mobile crane, tower crane, hook block).
- `png/`: every drawing above rendered once, black on transparent, 256 px (icons) or 640 px wide (cranes),
  by `render_art.cjs` (next to maker.py). At run time `design.py` recolours them to the theme (Pillow), so no browser
  is needed to make a PowerPoint.
