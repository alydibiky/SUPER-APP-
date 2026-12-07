"""The public build copy (Ali, 2026-12-07: "turn it public", then "hide the personal notes first").

This private repo keeps everything. The public repo holds only what a build needs: the code (app/), these
scripts and the build files, byte for byte as here, plus a short README. No notes (CLAUDE.md, HANDOFF.md,
PLAN.md, docs/, mockups/, ...) and no history: each copy is one new commit there.

  python3 scripts/build_copy.py <folder of the public repo's checkout>

It deletes everything in that folder except .git, writes the copy, then checks it: every file equal to this
repo's HEAD, nothing missing, nothing extra. Uncommitted changes here are never copied (HEAD only).
"""
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
KEEP = ["app", "scripts", ".github", ".gitignore"]
README = """# Super App — build copy

The code of a private, local-AI desktop app (Tauri + Rust + React), published only so its Windows
installer can be built and tested on GitHub. Plans and notes are kept elsewhere.

All rights reserved. Third-party parts keep their own licences (see their LICENSE files).
"""


def files(rev: str = "HEAD") -> list[str]:
    out = subprocess.run(["git", "ls-tree", "-r", "-z", "--name-only", rev, "--", *KEEP], cwd=ROOT,
                         capture_output=True, check=True).stdout.decode()
    return sorted(p for p in out.split("\0") if p)


def blob(path: str, rev: str = "HEAD") -> bytes:
    return subprocess.run(["git", "show", f"{rev}:{path}"], cwd=ROOT, capture_output=True, check=True).stdout


def mode(path: str, rev: str = "HEAD") -> str:
    out = subprocess.run(["git", "ls-tree", rev, "--", path], cwd=ROOT, capture_output=True, check=True).stdout.decode()
    return out.split()[0]


def write(dest: pathlib.Path, rev: str = "HEAD") -> int:
    if not (dest / ".git").exists():
        raise SystemExit(f"{dest} is not a git checkout")
    for p in dest.iterdir():
        if p.name != ".git":
            shutil.rmtree(p) if p.is_dir() and not p.is_symlink() else p.unlink()
    n = 0
    for f in files(rev):
        t = dest / f
        t.parent.mkdir(parents=True, exist_ok=True)
        if mode(f, rev) == "120000":  # a link: keep it a link
            t.symlink_to(blob(f, rev).decode())
        else:
            t.write_bytes(blob(f, rev))
            if mode(f, rev) == "100755":
                t.chmod(0o755)
        n += 1
    (dest / "README.md").write_text(README, encoding="utf-8")
    return n


def check(dest: pathlib.Path, rev: str = "HEAD") -> list[str]:
    """Every problem found; empty = the copy is exactly right."""
    want = set(files(rev))
    have = {p.relative_to(dest).as_posix() for p in dest.rglob("*")
            if (p.is_file() or p.is_symlink()) and ".git" not in p.relative_to(dest).parts[:1]}
    bad = [f"missing: {f}" for f in sorted(want - have)]
    bad += [f"extra: {f}" for f in sorted(have - want - {"README.md"})]
    for f in sorted(want & have):
        t = dest / f
        got = t.readlink().as_posix().encode() if t.is_symlink() else t.read_bytes()
        if got != blob(f, rev):
            bad.append(f"different: {f}")
    if (dest / "README.md").read_text(encoding="utf-8") != README:
        bad.append("different: README.md")
    return bad


def main(argv: list[str]) -> int:
    if len(argv) != 1:
        print(__doc__)
        return 2
    dest = pathlib.Path(argv[0]).resolve()
    n = write(dest)
    bad = check(dest)
    for b in bad:
        print(b)
    print(f"copied {n} files from {subprocess.run(['git', 'rev-parse', '--short', 'HEAD'], cwd=ROOT, capture_output=True, text=True).stdout.strip()}; problems: {len(bad)}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
