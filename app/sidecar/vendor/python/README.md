# Kept copies of the PDF libraries (vendored)

Rule (CLAUDE.md, "Reused open-source code"): keep a copy of each important project, so the app still builds
if the original is deleted or goes private. These are the exact files from PyPI, checked against the SHA-256
that PyPI publishes (2026-12-07), and the same versions `requirements.txt` pins.

| File | Project | Licence | Used for |
|---|---|---|---|
| `pypdf-6.17.0-py3-none-any.whl` | pypdf 6.17.0, github.com/py-pdf/pypdf | BSD-3-Clause | your own PDFs: merge, split, re-order, fill (`files/own_files.py`) |
| `pypdfium2-5.14.0-py3-none-win_amd64.whl` | pypdfium2 5.14.0 for Windows (the PX13), github.com/pypdfium2-team/pypdfium2 | BSD-3-Clause or Apache-2.0; PDFium inside: BSD-3-Clause (Google) | page pictures of PDFs (`files/pages.py`) |
| `pypdfium2-5.14.0-py3-none-manylinux_2_17_x86_64…whl` | the same, for Linux (tests here and on CI) | same | same |
| `pypdfium2-5.14.0.tar.gz` | its source | same | rebuilding if ever needed |
| `fsrs-6.3.0-py3-none-any.whl` | py-fsrs 6.3.0, github.com/open-spaced-repetition/py-fsrs (PyPI SHA-256 checked 2026-12-09) | MIT | flashcards: when each card comes back (`learn/cards.py`) |
| `tzdata-2025.3-py2.py3-none-any.whl` | tzdata 2025.3, github.com/python/tzdata (the IANA time-zone rules; Windows Python has none) | Apache-2.0 | Egypt's time and summer time for due dates |

`licenses/` holds every licence file shipped inside the wheels, including the parts built into PDFium
(abseil, FreeType, ICU, lcms, libjpeg-turbo, OpenJPEG, libpng, LLVM libc, simdutf, zlib). All allow
commercial use. ICU's file mentions the GPL only for its build-script macros (`aclocal.m4`), which are not in
the shipped library; LLVM is Apache-2.0 with LLVM exceptions.

Install from these copies only (no internet):
```
pip install --no-index --find-links app/sidecar/vendor/python pypdf==6.17.0 pypdfium2==5.14.0 fsrs==6.3.0 tzdata==2025.3
```
`files/test_vendor.py` checks on every run that the files match `SHA256SUMS`, that the versions match
`requirements.txt`, and that the licence files are here.
