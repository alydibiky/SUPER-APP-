"""Bring Ali's 14 Claude skill collections into the app (Ali, 2026-12-11: "download these skills to my app").

Each collection is pinned to an exact commit and copied (a vendored copy, so it survives if the original goes away)
into app/sidecar/skills-library/<collection>/ with its LICENSE and a SOURCE.md (address + commit). Only:
- licences safe for commercial use (MIT / Apache-2.0); a skill folder with its own other licence is left out;
- each skill once: the main `skills/` copy wins over the copies a repo makes for other tools (.cursor, .devin…);
- text, code and data files; no photos / videos / audio, nothing over 1 MB, no node_modules;
- a name already taken by an earlier collection gets the collection's short name added (the SKILL.md `name:` too).
The app then checks every skill with its own importer (test: skills_library.rs) before it can be added.
Run: python3 scripts/vendor_skills.py <folder with the clones>   (clones named owner_repo)"""
import json
import os
import re
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "app", "sidecar", "skills-library")
# (short name, owner/repo, title as in Ali's list, what it is for) — in Ali's list's order
COLLECTIONS = [
    ("taste", "Leonxlnx/taste-skill", "taste-skill", "design taste for pages and layouts"),
    ("impeccable", "pbakaus/impeccable", "impeccable", "catch AI-looking design"),
    ("security-audit", "cloudflare/security-audit-skill", "security-audit", "check code for security risks"),
    ("diagram-design", "cathrynlavery/diagram-design", "diagram-design", "clear diagrams"),
    ("superpowers", "obra/superpowers", "superpowers", "plan, test, review"),
    ("mattpocock", "mattpocock/skills", "skills (Matt Pocock)", "TypeScript and coding skills"),
    ("ponytail", "DietrichGebert/ponytail", "ponytail", "code review and tech debt"),
    ("anthropic", "anthropics/skills", "skills (Anthropic)", "documents, design, frontend-design and more"),
    ("ui-ux-pro-max", "nextlevelbuilder/ui-ux-pro-max-skill", "ui-ux-pro-max", "UI / UX design"),
    ("claude-mem", "thedotmack/claude-mem", "claude-mem", "keep context between sessions"),
    ("agent-skills", "addyosmani/agent-skills", "agent-skills", "engineering workflows"),
    ("caveman", "JuliusBrussee/caveman", "caveman", "short, plain answers"),
    ("humanizer", "blader/humanizer", "humanizer", "remove signs of AI writing"),
]
DROP_EXT = {".jpg", ".jpeg", ".png", ".gif", ".webp", ".avif", ".mp4", ".mov", ".webm", ".mp3", ".wav", ".ogg", ".zip", ".gz", ".tgz", ".exe", ".dll", ".so", ".dylib", ".woff", ".woff2", ".ttf", ".otf", ".ico", ".pdf", ".psd", ".sketch", ".fig"}
MAX_FILE = 1_000_000
SAFE = ("MIT License", "Apache License", "Permission is hereby granted")


def licence_kind(path):
    try:
        t = open(path, encoding="utf-8", errors="replace").read(3000)
    except OSError:
        return None
    return next((k for k in SAFE if k in t), None)


def rank(rel):
    parts = rel.split(os.sep)
    hidden = any(p.startswith(".") or p.endswith("-plugin") or p == "plugins" for p in parts)
    return (hidden, len(parts), rel)


def frontmatter_name(md):
    m = re.search(r"^name:\s*['\"]?([^'\"\n]+?)['\"]?\s*$", md.split("\n---", 1)[0], re.M)
    return m.group(1).strip() if m else None


def main(src):
    if os.path.isdir(OUT):
        shutil.rmtree(OUT)  # only the folder this script makes
    os.makedirs(OUT)
    index, taken = [], {"skill-creator"}  # the app's own built-in skill keeps its name
    for short, repo, title, what in COLLECTIONS:
        d = os.path.join(src, repo.replace("/", "_"))
        commit = os.popen(f"git -C '{d}' rev-parse HEAD").read().strip()
        lic = next((os.path.join(d, f) for f in os.listdir(d) if f.lower().startswith(("license", "licence"))), None)
        top_kind = licence_kind(lic) if lic else None
        found = {}
        for root, dirs, files in os.walk(d):
            dirs[:] = [x for x in dirs if x not in (".git", "node_modules")]
            if "SKILL.md" in files:
                rel = os.path.relpath(root, d)
                md = open(os.path.join(root, "SKILL.md"), encoding="utf-8", errors="replace").read()
                name = frontmatter_name(md) or os.path.basename(root)
                if name not in found or rank(rel) < rank(found[name]):
                    found[name] = rel
        skills, left_out = [], []
        for name, rel in sorted(found.items()):
            sd = os.path.join(d, rel)
            own = next((os.path.join(sd, f) for f in os.listdir(sd) if f.lower().startswith(("license", "licence"))), None)
            kind = licence_kind(own) if own else top_kind
            if not kind:
                left_out.append({"name": name, "why": "its licence isn't MIT or Apache-2.0"})
                continue
            # the same rules the app's importer uses (Claude's skill format): a real SKILL.md with a header, a name and a
            # description of at most 1,024 letters; a skill that breaks them is left out (its text is never edited)
            smd = os.path.join(sd, "SKILL.md")
            why = None
            if os.path.islink(smd) or not os.path.isfile(smd):
                why = "its SKILL.md is a link, not a file"
            else:
                txt0 = open(smd, encoding="utf-8", errors="replace").read().replace("\r\n", "\n")
                head = txt0[4:].split("\n---", 1)[0] if txt0.startswith("---\n") and "\n---" in txt0[4:] else None
                if head is None:
                    why = "its SKILL.md has no header"
                else:
                    dm = re.search(r"^description:\s*(.*(?:\n[ \t]+.*)*)", head, re.M)
                    desc = re.sub(r"\s+", " ", dm.group(1)).strip().strip("'\"") if dm else ""
                    if not desc:
                        why = "no description"
                    elif len(desc) > 1024:
                        why = f"its description is {len(desc)} letters (the format allows 1,024)"
            if why:
                left_out.append({"name": name, "why": why})
                continue
            new = name if name not in taken else f"{name}-{short}"
            new = re.sub(r"[^a-z0-9-]", "-", new.lower()).strip("-")[:64]
            taken.add(new)
            dest = os.path.join(OUT, short, new)
            n = 0
            for r2, d2, f2 in os.walk(sd):
                d2[:] = [x for x in d2 if x not in (".git", "node_modules")]
                for f in f2:
                    p = os.path.join(r2, f)
                    # the authors' own unit tests (test_*.py) aren't needed to use a skill, and the app never ships test files
                    if f.startswith("test_") and f.endswith(".py"):
                        continue
                    if os.path.splitext(f)[1].lower() in DROP_EXT or os.path.getsize(p) > MAX_FILE or os.path.islink(p):
                        continue
                    t = os.path.join(dest, os.path.relpath(p, sd))
                    os.makedirs(os.path.dirname(t), exist_ok=True)
                    shutil.copyfile(p, t)
                    n += 1
            # the app imports at most 200 files per skill: a big example gallery (assets/) is left out, then anything but
            # the instructions, references and scripts
            trimmed = ""
            allf = [os.path.join(r, f) for r, _, fs in os.walk(dest) for f in fs]
            if len(allf) > 200:
                shutil.rmtree(os.path.join(dest, "assets"), ignore_errors=True)
                trimmed = "the example gallery (assets/) is left out"
                allf = [os.path.join(r, f) for r, _, fs in os.walk(dest) for f in fs]
            if len(allf) > 200:
                keep = [x for x in allf if os.path.relpath(x, dest) == "SKILL.md" or os.path.relpath(x, dest).split(os.sep)[0] in ("scripts",) or x.endswith(".md")]
                for x in allf:
                    if x not in keep[:200]:
                        os.remove(x)
                trimmed += "; only the instructions, the .md references and scripts are kept"
            n = sum(len(fs) for _, _, fs in os.walk(dest))
            if new != name:
                sm = os.path.join(dest, "SKILL.md")
                txt = open(sm, encoding="utf-8").read()
                txt = re.sub(r"^name:.*$", f"name: {new}", txt, count=1, flags=re.M)
                open(sm, "w", encoding="utf-8").write(txt)
            skills.append({"name": new, "original_name": name, "from": rel.replace(os.sep, "/"), "files": n, "trimmed": trimmed})
        if lic:
            shutil.copyfile(lic, os.path.join(OUT, short, "LICENSE"))
        with open(os.path.join(OUT, short, "SOURCE.md"), "w", encoding="utf-8") as f:
            f.write(f"# {title}\n\nFrom https://github.com/{repo} at commit `{commit}` ({top_kind or 'per-skill licences'}).\n"
                    f"Copied by scripts/vendor_skills.py: skill folders only, no pictures/videos, files ≤ 1 MB.\n")
        index.append({"collection": short, "title": title, "repo": repo, "commit": commit, "licence": top_kind or "per skill",
                      "for": what, "skills": skills, "left_out": left_out})
    with open(os.path.join(OUT, "library.json"), "w", encoding="utf-8") as f:
        json.dump(index, f, ensure_ascii=False, indent=1)
    print(sum(len(c["skills"]) for c in index), "skills in", len(index), "collections;", sum(len(c["left_out"]) for c in index), "left out")


if __name__ == "__main__":
    main(sys.argv[1])
