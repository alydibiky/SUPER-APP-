"""DOC-U4 (Ali's tick 2026-12-06): Word pages turned into pictures and checked, like Claude does.

LibreOffice (MPL-2.0, used unchanged as a separate program) opens the saved .docx without a window and
prints it to PDF; pages.py then reads that PDF back exactly as for the app's own PDFs: every word there,
nothing at the page edge, no empty page, and small pictures for the file card.

Safety: LibreOffice runs with its own throw-away settings folder (never Ali's), no first-start screens,
no recovery, nothing from the network, a time limit, and on a COPY of the file in a new folder, so the
saved file is never touched. Macros: the files are the app's own (python-docx never writes macros), and
LibreOffice's default macro security does not run macros in a file opened this way.
PowerPoint pages are drawn by the app's own slide_svg.py (no LibreOffice needed).
"""
from __future__ import annotations

import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

WAIT = 90  # seconds: a big Word file on a busy laptop


class OfficeError(Exception):
    pass


def to_pdf(soffice: str, src: str, wait: int = WAIT) -> tuple[str, str]:
    """→ (pdf path, temp folder to remove after). Raises OfficeError with a short code."""
    if not soffice or not os.path.isfile(soffice):
        raise OfficeError("office_missing")
    work = tempfile.mkdtemp(prefix="sa_office_")
    try:
        ext = os.path.splitext(src)[1].lower()
        copy = os.path.join(work, "page" + ext)  # a plain ASCII name: Arabic names can't confuse the command line
        shutil.copyfile(src, copy)
        profile = pathlib.Path(work, "_profile").resolve().as_uri()
        args = [soffice, "--headless", "--norestore", "--nologo", "--nodefault", "--nolockcheck", "--nofirststartwizard",
                f"-env:UserInstallation={profile}", "--convert-to", "pdf", "--outdir", work, copy]
        try:
            subprocess.run(args, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                           timeout=wait, check=False, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
        except subprocess.TimeoutExpired as ex:
            raise OfficeError("office_slow") from ex
        pdf = os.path.join(work, "page.pdf")
        if not os.path.isfile(pdf) or os.path.getsize(pdf) < 100:
            raise OfficeError("office_failed")
        return pdf, work
    except BaseException:
        shutil.rmtree(work, ignore_errors=True)
        raise


def docx_texts(path: str) -> list:
    """Every text that is in the saved Word file (paragraphs, table cells, header band): what the page must show."""
    import docx
    d = docx.Document(path)
    out = [p.text for p in d.paragraphs]
    for t in d.tables:
        for row in t.rows:
            for c in row.cells:
                out += [p.text for p in c.paragraphs]
    return [t for t in out if t.strip()]


def check_docx(soffice: str, path: str) -> dict:
    """The same report as pages.check, for a saved Word file."""
    import pages
    pdf, work = to_pdf(soffice, path)
    try:
        return pages.check(pdf, docx_texts(path))
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    print(check_docx(sys.argv[1], sys.argv[2]))
