"""Attune auto-tester probe (helper Task 34): plain-words test script -> taps on an Android phone -> a bug report.

No Attune code. The driver is Android's own `adb` (source: AOSP, Apache-2.0; the ready-made Windows download is Google's
platform-tools r37.0.3 under the Android SDK licence, so the app downloads it from Google on Ali's OK, never ships it).
Pinned: platform-tools_r37.0.3-win.zip, 8,188,601 bytes,
SHA-256 89d108360a3bf2924d3bea837239edaccc22fd6ff5befd3787c4348a9fe4f09d (SHA-1 7fea85bc18d0480bc81d3603952d666f49496e5a).

Script, one step per line or separated by commas / "then":
    open Budgets, tap Add, type 250, tap Save, check the total says 1,250
Steps: open X · tap X · type X [in FIELD] · go back · wait N seconds · screenshot [NAME] ·
       check THING says/is/shows VALUE · THING should be VALUE · check the screen shows TEXT.
Some Egyptian Arabic verbs work too: افتح · اضغط / دوس · اكتب · ارجع · اتأكد إن.
Run on a phone (PX13):  python probe.py run script.txt --out report_dir [--serial ID] [--package org.app/.Main]
"""
from __future__ import annotations

import json
import os
import re
import subprocess
import sys
import time
import unicodedata
import xml.etree.ElementTree as ET
from dataclasses import dataclass, field
from decimal import Decimal, InvalidOperation

# ------------------------------------------------------------------------------------------------ cleaning words
_MARKS = dict.fromkeys(map(ord, "‎‏‪‫‬‭‮⁦⁧⁨⁩﻿‍️ـ"))
_DIGITS = {ord(a): str(i) for i, a in enumerate("٠١٢٣٤٥٦٧٨٩")} | {ord(a): str(i) for i, a in enumerate("۰۱۲۳۴۵۶۷۸۹")}
_DIGITS |= {ord("٬"): ",", ord("٫"): ".", ord(" "): " ", ord(" "): " ", ord(" "): " "}


def clean(s: str) -> str:
    """Same text, but: direction marks and emoji gone, Arabic/Persian digits -> 0-9, spaces collapsed."""
    s = unicodedata.normalize("NFKC", s).translate(_MARKS).translate(_DIGITS)
    s = "".join(ch for ch in s if unicodedata.category(ch) not in ("So", "Cs", "Co"))
    return re.sub(r"\s+", " ", s).strip()


def key(s: str) -> str:
    return clean(s).casefold().strip(" .!?:\"'“”")


_NUM = re.compile(r"-?\d[\d,]*(?:\.\d+)?")


def number(s: str):
    """First number in the text as a Decimal ("Total: 1,250.50 EGP" -> 1250.50), or None."""
    m = _NUM.search(clean(s))
    if not m:
        return None
    try:
        return Decimal(m.group(0).replace(",", ""))
    except InvalidOperation:
        return None


# ------------------------------------------------------------------------------------------------ the script
@dataclass
class Step:
    kind: str            # open tap type back wait shot check shows unclear
    said: str            # the words as written (shown in the report)
    a: str = ""          # label / text / thing
    b: str = ""          # field (type) or expected value (check)


_SPLIT = re.compile(r"\s*(?:(?<!\d),|,(?!\d)|،|;|\.(?!\d))\s*(?:and then\s+|then\s+|وبعدين\s+|بعدين\s+)?|\s+(?:and then|then|وبعدين|بعدين)\s+", re.I)
_LISTMARK = re.compile(r"^\s*(?:\d+[.)]|[-*•])\s+")
_P = [
    ("back", re.compile(r"^(?:go back|back|press back|tap back|ارجع(?: لورا)?)$", re.I)),
    ("wait", re.compile(r"^(?:wait|استنى)\s+(\d+)\s*(?:s|sec|secs|seconds?|ثواني|ثانية)?$", re.I)),
    ("shot", re.compile(r"^(?:take an?\s+)?screenshot(?:\s+(?:named\s+)?(.+))?$", re.I)),
    ("open", re.compile(r"^(?:open|go to|goto|افتح|روح على|روح ل)\s+(?:the\s+)?(.+?)(?:\s+(?:screen|page|tab))?$", re.I)),
    ("tap", re.compile(r"^(?:tap|press|click|hit|اضغط|دوس)\s+(?:on\s+|على\s+)?(?:the\s+)?(.+?)(?:\s+button)?$", re.I)),
    ("type", re.compile(r"^(?:type|enter|write|اكتب)\s+(.+?)(?:\s+(?:in|into|في)\s+(?:the\s+)?(.+?)(?:\s+(?:box|field))?)?$", re.I)),
    ("shows", re.compile(r"^(?:check|make sure|verify|اتأكد|تأكد)\s+(?:that\s+|إن\s+|ان\s+|أن\s+)?(?:the\s+|ال\s*)?(?:screen|page)\s+(?:shows|has|says|فيها)\s+(.+)$", re.I)),
    ("shows", re.compile(r"^(?:make sure|check)\s+(?:that\s+)?(.+?)\s+is on the screen$", re.I)),
    ("check", re.compile(r"^(?:check|make sure|verify|اتأكد|تأكد)\s+(?:that\s+|إن\s+|ان\s+|أن\s+)?(?:the\s+|ال\s*)?(.+?)\s+(?:says|shows|is|equals|=|بيقول|بيساوي|يساوي)\s+(.+)$", re.I)),
    ("check", re.compile(r"^(?:the\s+|ال\s*)?(.+?)\s+should\s+(?:be|say|show)\s+(.+)$", re.I)),
]


def _unquote(s: str) -> str:
    s = s.strip()
    return s[1:-1].strip() if len(s) >= 2 and s[0] in "\"'“" and s[-1] in "\"'”" else s


def parse(text: str) -> list[Step]:
    steps = []
    for line in text.replace("\r\n", "\n").replace("\r", "\n").split("\n"):
        line = _LISTMARK.sub("", clean(line))
        for part in _SPLIT.split(line):
            said = part.strip(" .!?")
            if not said:
                continue
            for kind, rx in _P:
                m = rx.match(said)
                if m:
                    g = [x or "" for x in m.groups()]
                    a, b = (_unquote(g[0]) if g else ""), (_unquote(g[1]) if len(g) > 1 else "")
                    steps.append(Step(kind, said, a, b))
                    break
            else:
                steps.append(Step("unclear", said))
    return steps


# ------------------------------------------------------------------------------------------------ the screen (uiautomator dump)
@dataclass
class Node:
    text: str
    desc: str
    rid: str
    cls: str
    clickable: bool
    focused: bool
    box: tuple

    @property
    def centre(self):
        x1, y1, x2, y2 = self.box
        return (x1 + x2) // 2, (y1 + y2) // 2

    @property
    def label(self):
        return self.text or self.desc


def nodes(xml_text: str) -> list[Node]:
    out = []
    for el in ET.fromstring(xml_text).iter("node"):
        nums = list(map(int, re.findall(r"-?\d+", el.get("bounds", "[0,0][0,0]"))))
        out.append(Node(el.get("text", ""), el.get("content-desc", ""), el.get("resource-id", ""), el.get("class", ""),
                        el.get("clickable") == "true", el.get("focused") == "true", tuple(nums[:4])))
    return out


def find(ns: list[Node], label: str):
    """Exact text/description first (clickable first), then 'starts with'. Never a loose 'somewhere inside' match."""
    k = key(label)
    for test in (lambda n: key(n.text) == k or key(n.desc) == k, lambda n: key(n.text).startswith(k) or key(n.desc).startswith(k)):
        hits = [n for n in ns if (n.text or n.desc) and test(n)]
        if hits:
            return sorted(hits, key=lambda n: not n.clickable)[0]
    return None


def find_thing(ns: list[Node], thing: str):
    """The node that holds a value: id ends with the thing ('total'), or its text starts with it ('Total: 1,250')."""
    k = key(thing)
    rid = re.sub(r"\W+", "_", k)
    for n in ns:
        if n.rid and n.rid.split("/")[-1].casefold() == rid:
            return n
    for n in ns:
        if n.text and key(n.text).startswith(k):
            return n
    return None


def _show(ns, n=6):
    seen = [n.label for n in ns if n.label][:n]
    return ", ".join(f"“{s}”" for s in seen) or "nothing readable"


# ------------------------------------------------------------------------------------------------ devices
class AdbDevice:
    """A real phone or emulator through `adb`. `run` is replaceable so the commands can be tested without a phone."""

    def __init__(self, serial: str | None = None, adb: str = "adb", run=None):
        self.base = [adb] + (["-s", serial] if serial else [])
        self.run = run or (lambda argv: subprocess.run(argv, capture_output=True, timeout=60, check=True).stdout)

    def start(self, package: str):
        return self.run(self.base + ["shell", "am", "start", "-W", "-n", package])

    def dump(self) -> str:
        self.run(self.base + ["shell", "uiautomator", "dump", "/sdcard/superapp_ui.xml"])
        out = self.run(self.base + ["exec-out", "cat", "/sdcard/superapp_ui.xml"])
        return out.decode("utf-8") if isinstance(out, bytes) else out

    def tap(self, x: int, y: int):
        return self.run(self.base + ["shell", "input", "tap", str(x), str(y)])

    def text(self, s: str):
        if not s.isascii():
            raise ValueError("adb can only type English letters and digits; Arabic needs a keyboard helper on the phone")
        esc = re.sub(r"([\\\"'`$&|;<>()*?!#~])", r"\\\1", s).replace(" ", "%s")
        return self.run(self.base + ["shell", "input", "text", esc])

    def back(self):
        return self.run(self.base + ["shell", "input", "keyevent", "4"])

    def screenshot(self, path: str):
        png = self.run(self.base + ["exec-out", "screencap", "-p"])
        with open(path, "wb") as f:
            f.write(png)


# ------------------------------------------------------------------------------------------------ running + report
@dataclass
class Result:
    n: int
    said: str
    ok: bool | None          # None = not run
    detail: str = ""
    shot: str = ""
    expected: str = ""
    got: str = ""


@dataclass
class Report:
    results: list = field(default_factory=list)

    @property
    def passed(self):
        return all(r.ok for r in self.results) and bool(self.results)

    def differed(self):
        return [r for r in self.results if r.ok is False]

    def markdown(self, title="Auto-test report") -> str:
        ok = sum(1 for r in self.results if r.ok)
        lines = [f"# {title}", "", f"**{'PASSED' if self.passed else 'FAILED'}**: {ok} of {len(self.results)} steps passed.", "",
                 "| # | Step | Result | Screenshot | Note |", "|---|---|---|---|---|"]
        for r in self.results:
            mark = "✅ pass" if r.ok else ("❌ fail" if r.ok is False else "⏭ not run")
            lines.append(f"| {r.n} | {r.said} | {mark} | {r.shot} | {r.detail} |")
        d = self.differed()
        if d:
            lines += ["", "## Where it differed"]
            for r in d:
                lines.append(f"- Step {r.n} “{r.said}”: " + (f"expected **{r.expected}**, the screen said **{r.got}**." if r.expected else r.detail))
        return "\n".join(lines) + "\n"

    def to_json(self):
        return json.dumps({"passed": self.passed, "steps": [r.__dict__ for r in self.results]}, ensure_ascii=False, indent=1)


def _slug(s):
    return re.sub(r"[^a-z0-9]+", "_", key(s).encode("ascii", "ignore").decode())[:40].strip("_") or "step"


def run(script: str, device, out_dir: str | None = None, package: str | None = None, sleep=time.sleep,
        ask=None, on_step=None) -> Report:
    """`ask(n, step)` → True to do a step that the app marked "asks first" (QA2: send, pay, delete, approve, confirm);
    False skips it. `on_step(result)` is told after each step (the screen ticks live)."""
    steps, rep, stop = parse(script), Report(), False
    if package:
        device.start(package)
    for i, st in enumerate(steps, 1):
        if stop:
            rep.results.append(Result(i, st.said, None, "not run (an earlier step could not be done)"))
            if on_step:
                on_step(rep.results[-1])
            continue
        if ask is not None and not ask(i, st):
            rep.results.append(Result(i, st.said, None, "skipped by you"))
            if on_step:
                on_step(rep.results[-1])
            continue
        r = Result(i, st.said, True)
        ns = nodes(device.dump())
        if st.kind == "unclear":
            r.ok, r.detail, stop = False, "not understood; please write it as one of the step kinds", True
        elif st.kind in ("open", "tap"):
            n = find(ns, st.a)
            if n is None:
                r.ok, r.detail, stop = False, f"could not find “{st.a}” on the screen (saw {_show(ns)})", True
            else:
                device.tap(*n.centre)
                r.detail = f"tapped “{n.label}”"
        elif st.kind == "type":
            if st.b:
                f = find(ns, st.b) or find_thing(ns, st.b)
                if f is None:
                    r.ok, r.detail, stop = False, f"could not find the box “{st.b}”", True
                else:
                    device.tap(*f.centre)
            if r.ok:
                try:
                    device.text(st.a)
                    r.detail = f"typed “{st.a}”"
                except ValueError as e:
                    r.ok, r.detail, stop = False, str(e), True
        elif st.kind == "back":
            device.back()
        elif st.kind == "wait":
            sleep(min(int(st.a), 30))
        elif st.kind == "shows":
            r.expected = st.a
            if find(ns, st.a) is None and not any(key(st.a) in key(n.label) for n in ns if n.label):
                r.ok, r.got, r.detail = False, _show(ns), "not on the screen"
        elif st.kind == "check":
            n = find_thing(ns, st.a)
            r.expected = st.b
            if n is None:
                r.ok, r.detail = False, f"could not find “{st.a}” on the screen (saw {_show(ns)})"
                r.expected = ""
            else:
                r.got = n.text or n.desc
                want, have = number(st.b), number(r.got)
                r.ok = (want == have) if want is not None else key(st.b) in key(r.got)
                r.detail = f"the screen says “{r.got}”"
        if out_dir is not None:
            r.shot = f"step{i:02d}_{_slug(st.said)}.png"
            device.screenshot(os.path.join(out_dir, r.shot))
        rep.results.append(r)
        if on_step:
            on_step(r)
    return rep


def main(argv):
    if len(argv) < 2 or argv[0] != "run":
        print(__doc__)
        return 2
    script = open(argv[1], encoding="utf-8").read()
    opt = dict(zip(argv[2::2], argv[3::2]))
    out = opt.get("--out", "attune_test_report")
    os.makedirs(out, exist_ok=True)
    rep = run(script, AdbDevice(opt.get("--serial"), opt.get("--adb", "adb")), out, opt.get("--package"))
    with open(os.path.join(out, "report.md"), "w", encoding="utf-8") as f:
        f.write(rep.markdown())
    with open(os.path.join(out, "report.json"), "w", encoding="utf-8") as f:
        f.write(rep.to_json())
    print(rep.markdown())
    return 0 if rep.passed else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
