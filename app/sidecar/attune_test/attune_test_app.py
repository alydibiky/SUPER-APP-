"""Attune tests (Ali's QA2, 2026-12-12): the app's runner for the auto-tester (probe.py).

One JSON request on the first line of stdin; answers as JSON lines on stdout.
  {"op": "parse", "script": "..."}            -> {"ok": true, "out": {"steps": [{"kind","said","a","b"}]}}
  {"op": "devices", "adb": "path"}            -> {"ok": true, "out": {"devices": [{"serial","model","state"}]}}
  {"op": "run", "script", "adb", "serial", "package", "out_dir", "ask": [step numbers], "device": "adb" | "sample:<bug>"}
     -> {"step": {...result}} after each step; before a step in `ask`: {"ask": n, "said": "..."} and waits for one line
        on stdin ("yes" does it, anything else skips it); at the end {"ok": true, "out": {"passed", "markdown", "steps"}}.
Which steps ask first is decided by the app (Rust: sites_store rules), not here.
"""
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe  # noqa: E402


def say(obj):
    sys.stdout.write(json.dumps(obj, ensure_ascii=False) + "\n")
    sys.stdout.flush()


def steps_json(script):
    return [{"kind": s.kind, "said": s.said, "a": s.a, "b": s.b} for s in probe.parse(script)]


def devices(adb):
    out = subprocess.run([adb, "devices", "-l"], capture_output=True, timeout=30, text=True, **quiet()).stdout
    found = []
    for line in out.splitlines()[1:]:
        parts = line.split()
        if len(parts) >= 2:
            model = next((p.split(":", 1)[1] for p in parts[2:] if p.startswith("model:")), "")
            found.append({"serial": parts[0], "state": parts[1], "model": model.replace("_", " ")})
    return found


def quiet():
    # Windows: no black window for adb (the app's rule: every program it starts hides its window)
    return {"creationflags": 0x08000000} if os.name == "nt" else {}


def device_for(req):
    d = req.get("device", "adb")
    if d.startswith("sample:"):
        from sample_app import SampleApp
        return SampleApp(bug=d.split(":", 1)[1])
    adb = req.get("adb") or "adb"
    run = lambda argv: subprocess.run(argv, capture_output=True, timeout=60, check=True, **quiet()).stdout  # noqa: E731
    return probe.AdbDevice(req.get("serial") or None, adb, run)


def main():
    req = json.loads(sys.stdin.readline() or "{}")
    op = req.get("op")
    try:
        if op == "parse":
            say({"ok": True, "out": {"steps": steps_json(req.get("script", ""))}})
        elif op == "devices":
            say({"ok": True, "out": {"devices": devices(req.get("adb") or "adb")}})
        elif op == "run":
            asks = set(int(n) for n in req.get("ask", []))
            out_dir = req.get("out_dir")
            if out_dir:
                os.makedirs(out_dir, exist_ok=True)

            def ask(n, st):
                if n not in asks:
                    return True
                say({"ask": n, "said": st.said})
                return sys.stdin.readline().strip().lower() == "yes"

            rep = probe.run(req.get("script", ""), device_for(req), out_dir, req.get("package") or None,
                            ask=ask, on_step=lambda r: say({"step": r.__dict__}))
            say({"ok": True, "out": {"passed": rep.passed, "markdown": rep.markdown("Attune test"), "steps": [r.__dict__ for r in rep.results]}})
        else:
            say({"ok": False, "refused": "bad_op"})
    except Exception as e:  # the app shows this in words
        say({"ok": False, "refused": re.sub(r"\s+", " ", str(e))[:300]})


if __name__ == "__main__":
    main()
