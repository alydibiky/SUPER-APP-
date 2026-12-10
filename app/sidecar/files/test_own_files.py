"""DOC-U5 generator: random PDF and Word files like Ali's (quotes, letters, forms; Arabic and English; half HARD) and a
random job on them (merge, split, pages, fill, replace, read), or a job that must be refused (every 4th case). The
right answer is worked out HERE from what the generator wrote, never from own_files.py, then compared with the file
that was made. Every case also checks: the originals are unchanged (SHA-256) and nothing is left behind on a refusal.

  python3 -I test_own_files.py run <from_seed> <n>        python3 -m pytest -q test_own_files.py  (OWN_N, default 2,500)
"""
from __future__ import annotations

import hashlib
import io
import json
import os
import random
import re
import shutil
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import own_files  # noqa: E402

BROWSER = os.environ.get("SA_BROWSER", "/opt/pw-browsers/chromium")

EN = ["LTM 1100", "crane", "Grove GMK", "transport", "site", "operator", "day rate", "Kuwait", "Al-Sayer Group", "quote",
      "total", "insurance", "rigging", "mobilisation", "500 t", "Liebherr", "permit", "Monday"]
AR = ["رافعة", "مجموعة الساير", "النقل", "الموقع", "عرض سعر", "الإجمالي", "تأمين", "يوم", "المشغل", "الكويت", "ليبهير", "٥٠٠ طن"]
EMOJI = ["🏗️", "✅", "📄"]


def phrase(r: random.Random, hard: bool, n: int = 4) -> str:
    words = [r.choice(EN + (AR if r.random() < 0.5 else [])) for _ in range(r.randint(2, n))]
    if hard:
        if r.random() < 0.3:
            words.append(str(r.randint(1, 99999)).translate(str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")))
        if r.random() < 0.15:
            words.append(r.choice(EMOJI))
        if r.random() < 0.2:
            words.insert(r.randrange(len(words) + 1), r.choice(["‏", "‎", " "]))
    else:
        if r.random() < 0.4:
            words.append(f"{r.randint(1, 9)},{r.randint(100, 999)}.{r.randint(0, 999):03d}")
    return " ".join(words)


def sha(p: str) -> str:
    return hashlib.sha256(open(p, "rb").read()).hexdigest()


# ---------- PDFs (reportlab, Latin text so the expected words are exact; Arabic goes into form values) ----------

def make_pdf(path: str, r: random.Random, n_pages: int, fields: list | None = None) -> list:
    """→ the page labels written (each page carries a unique label the test can look for)."""
    from reportlab.lib.pagesizes import A4, landscape, letter
    from reportlab.pdfgen import canvas
    size = r.choice([A4, letter, landscape(A4)])
    c = canvas.Canvas(path, pagesize=size)
    labels = []
    for i in range(n_pages):
        lab = f"PAGE-{r.randint(10 ** 7, 10 ** 8 - 1)}"
        labels.append(lab)
        c.setFont("Helvetica", 12)
        c.drawString(60, size[1] - 80, lab)
        c.drawString(60, size[1] - 110, r.choice(EN) + " " + str(r.randint(1, 999)))
        if fields and i == 0:
            y = size[1] - 160
            for name, kind in fields:
                if kind == "text":
                    c.acroForm.textfield(name=name, x=60, y=y, width=300, height=20, value="")
                else:
                    c.acroForm.checkbox(name=name, x=60, y=y, size=14, checked=False)
                y -= 30
        c.showPage()
    c.save()
    return labels


def pdf_labels(path: str) -> list:
    import pypdfium2 as pdfium
    doc = pdfium.PdfDocument(path)
    try:
        out = []
        for i in range(len(doc)):
            t = doc[i].get_textpage().get_text_range()
            out.append(next((w for w in t.split() if w.startswith("PAGE-")), "?"))
        return out
    finally:
        doc.close()


# ---------- Word (python-docx; text split over random runs, like Word does) ----------

def add_runs(p, text: str, r: random.Random):
    cuts = sorted({r.randrange(len(text) + 1) for _ in range(r.randint(0, 4))}) if text else []
    parts, at = [], 0
    for c in cuts + [len(text)]:
        parts.append(text[at:c])
        at = c
    for part in parts:
        if part:
            run = p.add_run(part)
            run.bold = r.random() < 0.3


def make_docx(path: str, r: random.Random, hard: bool, blanks: list | None = None, headings: int = 0, extras: bool = True) -> list:
    """→ the body texts in order (paragraphs and whole tables), as own_files compares them."""
    import docx
    d = docx.Document()
    if r.random() < 0.5:
        for p in d.styles:
            pass
    body = []
    if hard and r.random() < 0.3:
        st = d.styles.add_style(f"Ali Style {r.randint(1, 99)}", 1)
        st.font.size = docx.shared.Pt(13)
    n = r.randint(1, 20)  # 1 to 20 paragraphs (was 2–8: too few different files)
    order = list(range(n))
    h_at = sorted(r.sample(order, min(headings, n))) if headings else []
    blanks = list(blanks or [])
    for i in range(n):
        if i in h_at:
            t = "Section " + phrase(r, hard, 3)
            d.add_heading(t, 1)
            body.append(own_files.norm(t))
            continue
        t = phrase(r, hard, 6)
        while blanks and r.random() < 0.6:
            b = blanks.pop()
            t += " " + b + " " + phrase(r, hard, 2)
        kind = r.random()
        if extras and kind < 0.15:
            p = d.add_paragraph(style="List Bullet" if r.random() < 0.5 else "List Number")
        else:
            p = d.add_paragraph()
        add_runs(p, t, r)
        if own_files.norm(t):
            body.append(own_files.norm(t))
        if extras and kind > 0.85:
            rows = [[phrase(r, hard, 2) for _ in range(3)] for _ in range(r.randint(1, 3))]
            tb = d.add_table(rows=len(rows), cols=3)
            for ri, row in enumerate(rows):
                for ci, v in enumerate(row):
                    tb.cell(ri, ci).text = v
            joined = own_files.norm("".join(v for row in rows for v in row))
            if joined:
                body.append(joined)
        if extras and 0.75 < kind <= 0.85:
            from PIL import Image
            buf = io.BytesIO()
            Image.new("RGB", (8, 8), (r.randrange(256), 0, 0)).save(buf, "PNG")
            buf.seek(0)
            d.add_picture(buf)
    for b in blanks:  # whatever did not fit goes in a last paragraph
        p = d.add_paragraph()
        add_runs(p, "Name: " + b, r)
        body.append(own_files.norm("Name: " + b))
    d.save(path)
    return body


def blank_text(name: str, r: random.Random, hard: bool) -> str:
    if hard and r.random() < 0.4:
        return "«" + (" " if r.random() < 0.3 else "") + name + "»"
    return "{{" + (" " if hard and r.random() < 0.5 else "") + name + (" " if hard and r.random() < 0.5 else "") + "}}"


BLANK_NAMES = ["name", "client", "date", "total", "اسم العميل", "التاريخ", "crane model", "site"]


def all_texts(path: str) -> list:
    import docx
    return [own_files.norm(p.text) for p in own_files.all_paragraphs(docx.Document(path)) if own_files.norm(p.text)]


# ---------- one case ----------

def one(seed: int) -> dict:
    r = random.Random(seed)
    hard = seed % 2 == 1
    edge = seed % 4 == 0
    d = tempfile.mkdtemp(prefix="sa_own_")
    src = os.path.join(d, "mine")
    out = os.path.join(d, "out")
    os.makedirs(src)
    os.makedirs(out)
    try:
        job = r.choice(["merge_pdf", "split_pdf", "pages", "fill_pdf", "fill_docx", "replace", "merge_docx", "split_docx", "read"])
        shape = job + ("-hard" if hard else "") + ("-edge" if edge else "")
        bad = []
        files, spec, expect = [], {}, None
        name = lambda ext: os.path.join(src, r.choice(["Quote", "عرض سعر", "Letter Al-Sayer", "Form", "contract"]) + f" {len(files) + 1}.{ext}")  # noqa: E731

        if job == "merge_pdf":
            labs = []
            for _ in range(r.randint(2, 5)):
                p = name("pdf")
                labs += make_pdf(p, r, r.randint(1, 6))
                files.append(p)
            spec = {"op": "merge", "files": files}
            expect = ("pdf", [labs])
            if edge:
                p = name("docx")
                make_docx(p, r, hard)
                files.append(p)
                expect = ("refused", "merge_mixed")
        elif job == "split_pdf":
            p = name("pdf")
            n = r.randint(1, 30)
            labs = make_pdf(p, r, n)
            files.append(p)
            if r.random() < 0.4:
                spec = {"op": "split", "files": files}
                expect = ("pdf", [[x] for x in labs])
            else:
                parts, want = [], []
                for _ in range(r.randint(1, 4)):
                    a = r.randint(1, n)
                    b = r.randint(a, n)
                    parts.append([[a, b]] if r.random() < 0.5 else list(range(a, b + 1)))
                    want.append(labs[a - 1:b])
                spec = {"op": "split", "files": files, "parts": parts}
                expect = ("pdf", want)
            if edge:
                spec["parts"] = [[[1, n + r.randint(1, 5)]]]
                expect = ("refused", "pages")
        elif job == "pages":
            p = name("pdf")
            n = r.randint(1, 25)
            labs = make_pdf(p, r, n)
            files.append(p)
            keep = r.sample(range(1, n + 1), r.randint(1, n))
            turn = {str(k): r.choice([90, 180, 270]) for k in r.sample(keep, r.randint(0, len(keep)))}
            spec = {"op": "pages", "files": files, "keep": keep, "turn": turn}
            expect = ("pdf", [[labs[k - 1] for k in keep]], turn)
            if edge:
                if r.random() < 0.5:
                    spec["keep"] = keep + [0 if r.random() < 0.5 else n + 1]
                    expect = ("refused", "pages")
                else:
                    spec["turn"] = {str(keep[0]): 45}
                    expect = ("refused", "turn")
        elif job == "fill_pdf":
            p = name("pdf")
            fields = [(f"f{i}_{r.choice(['name', 'client', 'date', 'total', 'site'])}", "text" if r.random() < 0.8 else "box") for i in range(r.randint(1, 6))]
            make_pdf(p, r, r.randint(1, 3), fields)
            files.append(p)
            values = {}
            for f, kind in fields:
                if r.random() < 0.8 or not values:
                    values[f] = phrase(r, hard, 3) if kind == "text" else r.choice(["yes", "no", "نعم", "x", ""])
            spec = {"op": "fill", "files": files, "values": values}
            expect = ("fill_pdf", values, dict(fields))
            if edge:
                spec["values"] = {**values, "no such field " + str(r.randint(1, 9)): "x"}
                expect = ("refused", "unknown_fields")
        elif job == "fill_docx":
            p = name("docx")
            names = r.sample(BLANK_NAMES, r.randint(1, 4))
            raw = [blank_text(nm, r, hard) for nm in names]
            make_docx(p, r, hard, raw)
            files.append(p)
            values = {nm: phrase(r, hard, 3) for nm in names if r.random() < 0.8} or {names[0]: "Al-Sayer"}
            spec = {"op": "fill", "files": files, "values": values}
            before = all_texts(p)
            want = []
            for t in before:
                for nm, raw_b in zip(names, raw):
                    if nm in values:
                        t = t.replace(own_files.norm(raw_b), own_files.norm(values[nm]))
                want.append(own_files.norm(t))
            expect = ("docx", [want])
            if edge:
                spec["values"] = {**values, "not a blank": "x"}
                expect = ("refused", "unknown_fields")
        elif job == "replace":
            p = name("docx")
            make_docx(p, r, hard)
            files.append(p)
            before = all_texts(p)
            words = sorted({w for t in before for w in t.split(" ") if len(w) >= 3 and "‏" not in w and "‎" not in w})
            pairs = []
            for w in r.sample(words, min(len(words), r.randint(1, 3))):
                new = r.choice([w + " Co", "", phrase(r, hard, 2), w.upper()])
                pairs.append([w, new])
            if not pairs:
                pairs = [["zzz", "y"]]
            spec = {"op": "replace", "files": files, "pairs": pairs}
            # all pairs at once, longest first (the generator's own regex, not the app's code): the order of the
            # pairs must not matter. Found by seed 502089: "day" used to eat the "day" in "Monday".
            alt = re.compile("|".join(re.escape(o) for o, _ in sorted(pairs, key=lambda x: -len(x[0]))))
            to = dict(pairs)
            want = [own_files.norm(alt.sub(lambda m: to[m.group(0)], t)) for t in before]
            expect = ("docx", [[x for x in want if x]]) if pairs[0][0] != "zzz" else ("refused", "not_found")
            if edge:
                spec["pairs"] = pairs + [["no-such-word-" + str(r.randint(1, 999)), "x"]]
                expect = ("refused", "not_found")
        elif job == "merge_docx":
            bodies = []
            for _ in range(r.randint(2, 4)):
                p = name("docx")
                bodies += make_docx(p, r, hard)
                files.append(p)
            spec = {"op": "merge", "files": files}
            expect = ("docx_body", [bodies])
            if edge:
                import docx
                dd = docx.Document(files[-1])
                para = dd.paragraphs[0]
                if not para.runs:
                    para.add_run("x")
                dd.add_comment(para.runs, text="check this", author="Ali")
                dd.save(files[-1])
                expect = ("refused", "cant_copy")
        elif job == "split_docx":
            p = name("docx")
            k = r.randint(1, 8)
            body = make_docx(p, r, hard, headings=k)
            files.append(p)
            spec = {"op": "split", "files": files}
            heads = [i for i, t in enumerate(body) if t.startswith("Section ")]
            starts = heads if heads and heads[0] == 0 else [0] + heads
            want = [body[a:b] for a, b in zip(starts, starts[1:] + [len(body)])]
            expect = ("docx_body", want)
            if edge:
                p2 = name("docx")
                make_docx(p2, r, hard, headings=0)
                spec["files"] = [p2]
                files.append(p2)
                expect = ("refused", "no_headings")
        else:  # read
            if r.random() < 0.5:
                p = name("pdf")
                labs = make_pdf(p, r, r.randint(1, 30))
                expect = ("read_pdf", labs)
            else:
                p = name("docx")
                body = make_docx(p, r, hard)
                expect = ("read_docx", body)
            files.append(p)
            spec = {"op": "read", "files": files}
            if edge and r.random() < 0.5:
                junk = os.path.join(src, "not really.pdf")
                with open(junk, "wb") as f:
                    f.write(b"MZ this is a program, not a PDF " * 20)
                spec["files"] = [junk]
                files.append(junk)
                expect = ("read_other", "other")  # U3: any type is accepted; a fake PDF is listed as "can't open yet"
            elif edge:
                import pypdf
                locked = os.path.join(src, "locked.pdf")
                make_pdf(locked, r, r.randint(1, 3))
                w = pypdf.PdfWriter(clone_from=locked)
                w.encrypt(r.choice(["1234", "secret", "كلمة"]))
                w.write(locked)
                spec["files"] = [locked]
                files.append(locked)
                expect = ("refused", "locked")

        sums = {f: sha(f) for f in files}
        res = own_files.run(json.loads(json.dumps(spec)), out, browser=BROWSER)
        if any(sha(f) != h for f, h in sums.items()):
            bad.append("an original changed")
        if set(os.listdir(src)) != {os.path.basename(f) for f in files}:
            bad.append("files appeared next to the originals")
        made = os.listdir(out)
        kind = expect[0]
        if kind == "refused":
            if res.get("ok") or res.get("refused") != expect[1]:
                bad.append(f"should refuse {expect[1]}: got {str(res)[:160]}")
            if made:
                bad.append(f"left behind: {made}")
        elif not res.get("ok"):
            bad.append(f"refused: {res.get('refused')} {str(res.get('detail'))[:160]}")
        elif kind == "pdf":
            got = [pdf_labels(m["path"]) for m in res["made"]]
            if got != expect[1]:
                bad.append(f"pages {got[:3]} != {expect[1][:3]}")
            if len(expect) > 2:
                import pypdf
                rd = pypdf.PdfReader(res["made"][0]["path"])
                for pos, k in enumerate(spec["keep"]):
                    want_rot = expect[2].get(str(k), 0)
                    if rd.pages[pos].rotation % 360 != want_rot % 360:
                        bad.append(f"page {pos + 1} turned {rd.pages[pos].rotation}, wanted {want_rot}")
        elif kind == "fill_pdf":
            got = own_files.pdf_fields(res["made"][0]["path"])
            for k, v in expect[1].items():
                if expect[2][k] == "text" and own_files.latin_ok(v) and got.get(k, {}).get("value") != v:
                    bad.append(f"field {k} = {got.get(k)} wanted {v!r}")
                if expect[2][k] == "text" and not own_files.latin_ok(v):
                    # printed on the page by the browser engine: no field left, every letter on the page
                    import pages
                    if k in got:
                        bad.append(f"field {k} still a field")
                    letters = pages.letters(pages.norm(" ".join(own_files.pdf_texts(res["made"][0]["path"]))))
                    for w in pages.norm(v).split():
                        lw = pages.letters(w)
                        if lw and lw not in letters and lw[::-1] not in letters:
                            bad.append(f"{w!r} of {k} not on the page")
                if expect[2][k] == "box":
                    on = got.get(k, {}).get("value", "") not in ("", "/Off")
                    if on != (v.strip().lower() in ("yes", "نعم", "x")):
                        bad.append(f"box {k} on={on} for {v!r}")
        elif kind == "docx":
            got = all_texts(res["made"][0]["path"])
            if got != [x for x in expect[1][0] if x]:
                bad.append(f"text {got[:2]} != {expect[1][0][:2]}")
        elif kind == "docx_body":
            import docx
            got = [own_files.body_texts(docx.Document(m["path"])) for m in res["made"]]
            if got != expect[1]:
                bad.append(f"body parts {[len(g) for g in got]} != {[len(w) for w in expect[1]]}")
        elif kind == "read_pdf":
            f0 = res["files"][0]
            if f0["pages"] != len(expect[1]) or not all(lab in t for lab, t in zip(expect[1], f0["text"])):
                bad.append("read pdf wrong")
        elif kind == "read_other":
            f0 = res["files"][0]
            if f0["type"] != "other" or f0.get("note") != "cant_open_yet" or "text" in f0:
                bad.append(f"fake file read as {f0.get('type')}")
        elif kind == "read_docx":
            if res["files"][0]["paragraphs"] != [x[:500] for x in expect[1]]:
                bad.append("read docx wrong")
        if res.get("ok") and kind not in ("read_pdf", "read_docx", "read_other"):
            names = [m["name"] for m in res["made"]]
            if sorted(names) != sorted(made) or any(os.path.basename(f) in names for f in files):
                bad.append(f"made names {names} vs folder {made}")
        # the finer shape: job + mode + how many files, their name kinds, and the size of each instruction
        def size(v):
            return len(v) if isinstance(v, (list, dict, str)) else 1
        names = "".join("a" if any("\u0600" <= ch <= "\u06ff" for ch in os.path.basename(f)) else "e" for f in files)
        def parts(f):  # a file's own make-up: PDF pages, or Word paragraphs + tables
            try:
                if f.endswith(".pdf"):
                    import pypdf
                    return "p" + str(len(pypdf.PdfReader(f).pages))
                if f.endswith(".docx"):
                    import docx
                    dd = docx.Document(f)
                    return f"w{len(dd.paragraphs)}t{len(dd.tables)}"
            except Exception:  # noqa: BLE001 — a broken or locked file is its own shape
                return "bad"
            return "o"
        kb = "-".join((parts(f) + "k" + str(os.path.getsize(f) // 1024)) if os.path.isfile(f) else "x" for f in files)
        shape += f"|f{len(files)}{names}|{kb}|" + ",".join(f"{k}{size(spec[k])}" for k in sorted(spec) if k not in ("op", "files"))
        return {"seed": seed, "shape": shape, "edge": edge, "bad": bad}
    except Exception as ex:  # noqa: BLE001 — a crash in a case is a finding, reported like any other
        return {"seed": seed, "shape": "crash", "edge": edge, "bad": [f"crash: {type(ex).__name__}: {str(ex)[:160]}"]}
    finally:
        shutil.rmtree(d, ignore_errors=True)


def run(start: int, n: int, par: int = 4) -> dict:
    from multiprocessing import Pool
    with Pool(par) as pool:
        rows = pool.map(one, range(start, start + n), chunksize=8)
    return {"n": n, "edge": sum(r["edge"] for r in rows), "wrong": sum(bool(r["bad"]) for r in rows),
            "shapes": len({r["shape"] for r in rows}), "shape_share": round(len({r["shape"] for r in rows}) / max(n, 1), 3), "examples": [(r["seed"], r["shape"], r["bad"][:2]) for r in rows if r["bad"]][:10]}


class OwnFiles(unittest.TestCase):
    def test_sample(self):
        res = run(500_001, int(os.environ.get("OWN_N", "2500")))
        print("\nown files generator:", json.dumps(res, ensure_ascii=False))
        self.assertEqual(res["examples"], [])

    def test_pair_order_never_matters(self):
        # seed 502089: "day" → … ran first and broke "Monday", so "Monday" was "not found"
        import docx
        d = tempfile.mkdtemp()
        try:
            src = os.path.join(d, "L.docx")
            doc = docx.Document()
            p = doc.add_paragraph()
            p.add_run("Mon").bold = True
            p.add_run("day 5 days, day rate")
            doc.save(src)
            texts = []
            for pairs in ([["day", "X"], ["Monday", "Y"]], [["Monday", "Y"], ["day", "X"]]):
                out = os.path.join(d, "o" + str(len(texts)))
                os.makedirs(out)
                res = own_files.run({"op": "replace", "files": [src], "pairs": pairs}, out)
                self.assertTrue(res["ok"], res)
                texts.append(docx.Document(res["made"][0]["path"]).paragraphs[0].text)
            self.assertEqual(texts, ["Y 5 Xs, X rate"] * 2)
            res = own_files.run({"op": "replace", "files": [src], "pairs": [["day", "a"], ["day", "b"]]}, d)
            self.assertEqual(res.get("refused"), "replace_what")
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_never_replaces_a_file(self):
        d = tempfile.mkdtemp()
        try:
            make_pdf(os.path.join(d, "Q.pdf"), random.Random(1), 2)
            open(os.path.join(d, "Q (edited).pdf"), "wb").write(b"mine")
            res = own_files.run({"op": "pages", "files": [os.path.join(d, "Q.pdf")], "keep": [2, 1]}, d)
            self.assertEqual(res["made"][0]["name"], "Q (edited) 2.pdf")
            self.assertEqual(open(os.path.join(d, "Q (edited).pdf"), "rb").read(), b"mine")
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_locked_and_linked_files_are_refused(self):
        import pypdf
        d = tempfile.mkdtemp()
        try:
            p = os.path.join(d, "Q.pdf")
            make_pdf(p, random.Random(2), 1)
            w = pypdf.PdfWriter(clone_from=p)
            w.encrypt("secret")
            w.write(os.path.join(d, "L.pdf"))
            self.assertEqual(own_files.run({"op": "read", "files": [os.path.join(d, "L.pdf")]}, d)["refused"], "locked")
            try:  # Windows: a link needs admin rights or Developer Mode (WinError 1314); the check runs where it can
                os.symlink(p, os.path.join(d, "link.pdf"))
            except OSError:
                pass
            else:
                self.assertEqual(own_files.run({"op": "read", "files": [os.path.join(d, "link.pdf")]}, d)["refused"], "no_file")
            self.assertEqual(own_files.run({"op": "replace", "files": [p], "pairs": [["PAGE", "x"]]}, d)["refused"], "pdf_text")
            self.assertEqual(own_files.run({"op": "delete", "files": [p]}, d)["refused"], "op")
        finally:
            shutil.rmtree(d, ignore_errors=True)


if __name__ == "__main__":
    if len(sys.argv) >= 4 and sys.argv[1] == "run":
        print(json.dumps(run(int(sys.argv[2]), int(sys.argv[3])), ensure_ascii=False, indent=1))
    else:
        unittest.main()
