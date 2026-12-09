"""The kept copies of pypdf and pypdfium2 (vendor/python): exact bytes, same versions as requirements.txt,
licences present. A changed or missing copy fails here, before it can reach a build."""
import hashlib
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
VEND = ROOT / "vendor" / "python"


def sums():
    out = {}
    for line in (VEND / "SHA256SUMS").read_text().splitlines():
        h, name = line.split(maxsplit=1)
        out[name.strip()] = h
    return out


def test_every_copy_matches_its_checksum():
    s = sums()
    files = sorted(p.name for p in VEND.iterdir() if p.suffix in (".whl", ".gz"))
    assert files == sorted(s), "a copy is missing or not listed"
    for name, h in s.items():
        assert re.fullmatch(r"[0-9a-f]{64}", h)
        assert hashlib.sha256((VEND / name).read_bytes()).hexdigest() == h, name


def test_versions_match_requirements():
    req = (ROOT / "requirements.txt").read_text()
    for pkg in ("pypdf", "pypdfium2", "fsrs", "tzdata"):
        m = re.search(rf"^{pkg}==([0-9.]+)", req, re.M)
        assert m, pkg
        have = [n for n in sums() if n.startswith(f"{pkg}-{m.group(1)}-") or n == f"{pkg}-{m.group(1)}.tar.gz"]
        assert have, f"{pkg} {m.group(1)} has no kept copy"
    # the Windows copy (the PX13) is always there
    assert any(n.startswith("pypdfium2-") and n.endswith("win_amd64.whl") for n in sums())


def test_licences_kept():
    lic = VEND / "licenses"
    assert "BSD" in (lic / "pypdf-6.17.0" / "LICENSE").read_text() or "Redistribution" in (lic / "pypdf-6.17.0" / "LICENSE").read_text()
    assert "MIT" in (lic / "fsrs-6.3.0" / "LICENSE").read_text()
    assert (lic / "tzdata-2025.3" / "licenses" / "LICENSE_APACHE").is_file()
    base = lic / "pypdfium2-5.14.0"
    for f in ("LICENSES/Apache-2.0.txt", "LICENSES/BSD-3-Clause.txt", "data/windows_x64/BUILD_LICENSES/pdfium.txt"):
        assert (base / f).is_file(), f
