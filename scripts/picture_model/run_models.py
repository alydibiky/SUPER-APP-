"""Task 25: measure picture models on the 30 test pictures (make_pictures.cjs), one model at a time.
For each model: download the GGUF + mmproj pinned to a commit (Hugging Face), start llama-server once (CPU), ask the
30 questions (temperature 0), grade, record seconds per picture and the server's peak memory, then DELETE the files.
  python3 -I run_models.py <llama-server> <pics dir> <work dir> <out.json> [model ids...]
Grading: Eastern digits → Western, thousands separators removed, Arabic letter forms folded; a number must appear as a
number (12000 = 12,000 = ١٢٬٠٠٠; 18.5 ≠ 185); words: any of the "|" spellings; "range:a-b" = any number in a..b."""
from __future__ import annotations

import base64
import json
import os
import re
import subprocess
import sys
import time
import urllib.request

MODELS = {  # id: (repo, commit, model file, mmproj file, licence)
    "qwen3vl-2b": ("Qwen/Qwen3-VL-2B-Instruct-GGUF", "52d6c8ffea26", "Qwen3VL-2B-Instruct-Q4_K_M.gguf", "mmproj-Qwen3VL-2B-Instruct-Q8_0.gguf", "Apache-2.0"),
    "qwen3vl-4b": ("Qwen/Qwen3-VL-4B-Instruct-GGUF", "1cd86afb9a95", "Qwen3VL-4B-Instruct-Q4_K_M.gguf", "mmproj-Qwen3VL-4B-Instruct-Q8_0.gguf", "Apache-2.0"),
    "qwen3vl-8b": ("Qwen/Qwen3-VL-8B-Instruct-GGUF", "f982a07559d4", "Qwen3VL-8B-Instruct-Q4_K_M.gguf", "mmproj-Qwen3VL-8B-Instruct-Q8_0.gguf", "Apache-2.0"),
    "smolvlm2-2.2b": ("ggml-org/SmolVLM2-2.2B-Instruct-GGUF", "1bc3c9f74cea", "SmolVLM2-2.2B-Instruct-Q4_K_M.gguf", "mmproj-SmolVLM2-2.2B-Instruct-Q8_0.gguf", "Apache-2.0"),
    "internvl3-2b": ("ggml-org/InternVL3-2B-Instruct-GGUF", "f763aa88f2ad", "InternVL3-2B-Instruct-Q4_K_M.gguf", "mmproj-InternVL3-2B-Instruct-Q8_0.gguf", "Apache-2.0 (tag)"),
}
FIX = {  # better answer keys for the scenes / words (see make_pictures.cjs)
    "05.png": ["range:175-185"], "11.png": ["15", "2026", "december|ديسمبر|12"], "12.png": ["النيل|nile"],
    "18.png": ["السويس|suez"], "21.png": ["samir|سمير"], "26.png": ["yellow|اصفر"], "27.png": ["triangle|مثلث"],
    "29.png": ["3:00|3 o|three o|٣:٠٠|الساعه 3|الساعة 3"],
}
_E = str.maketrans("٠١٢٣٤٥٦٧٨٩۰۱۲۳۴۵۶۷۸۹", "01234567890123456789")
_L = str.maketrans("أإآىةؤئ", "اااي" + "هوي")


def norm(s: str) -> str:
    s = s.translate(_E).replace("٫", ".").replace("٬", ",").translate(_L).casefold()
    s = re.sub(r"[ً-ْ‎‏]", "", s)
    return re.sub(r"(?<=\d)[,\s](?=\d{3}\b)", "", s)


_WORDS = {"zero": 0, "one": 1, "two": 2, "three": 3, "four": 4, "five": 5, "six": 6, "seven": 7, "eight": 8, "nine": 9,
          "ten": 10, "واحد": 1, "اتنين": 2, "اثنين": 2, "ثلاث": 3, "ثلاثه": 3, "تلاته": 3, "اربع": 4, "اربعه": 4,
          "خمس": 5, "خمسه": 5, "سته": 6, "ست": 6}


def ok(answer: str, need: list[str]) -> bool:
    a = norm(answer)
    # small numbers written as words count too ("three yellow hats" = 3), found when re-reading the answers
    a = re.sub(r"(?<![\w])(" + "|".join(sorted(_WORDS, key=len, reverse=True)) + r")(?![\w])", lambda m: f"{m.group(1)} {_WORDS[m.group(1)]}", a)
    nums = [float(x) for x in re.findall(r"\d+(?:\.\d+)?", a)]
    for tok in need:
        if tok.startswith("range:"):
            lo, hi = map(float, tok[6:].split("-"))
            if not any(lo <= n <= hi for n in nums):
                return False
        elif re.fullmatch(r"\d+(\.\d+)?", tok) and len(tok) < 6:
            if float(tok) not in nums:
                return False
        elif tok.isdigit():
            if tok not in re.sub(r"(?<=\d)[\s-](?=\d)", "", a):
                return False
        elif not any(norm(alt) in a for alt in tok.split("|")):
            return False
    return True


def fetch(repo, commit, fname, work):
    dst = os.path.join(work, fname)
    if not os.path.exists(dst):
        url = f"https://huggingface.co/{repo}/resolve/{commit}/{fname}"
        subprocess.run(["curl", "-sSfL", "-A", "generic-client", "--retry", "3", "-o", dst + ".part", url], check=True)
        os.rename(dst + ".part", dst)
    return dst


def ask(port, img, q):
    body = {"messages": [{"role": "user", "content": [
        {"type": "image_url", "image_url": {"url": "data:image/png;base64," + base64.b64encode(open(img, "rb").read()).decode()}},
        {"type": "text", "text": q + " Answer briefly."}]}], "temperature": 0, "max_tokens": 80}
    req = urllib.request.Request(f"http://127.0.0.1:{port}/v1/chat/completions", json.dumps(body).encode(), {"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=900) as r:
        return json.load(r)["choices"][0]["message"]["content"]


def peak_kb(pid):
    try:
        for line in open(f"/proc/{pid}/status"):
            if line.startswith("VmHWM:"):
                return int(line.split()[1])
    except OSError:
        return 0
    return 0


def main():
    server, pics, work, out = sys.argv[1:5]
    ids = sys.argv[5:] or list(MODELS)
    qa = json.load(open(os.path.join(pics, "qa.json")))
    results = json.load(open(out)) if os.path.exists(out) else {}
    os.makedirs(work, exist_ok=True)
    for mid in ids:
        repo, commit, mf, pf, lic = MODELS[mid]
        t0 = time.time()
        m, p = fetch(repo, commit, mf, work), fetch(repo, commit, pf, work)
        dl = time.time() - t0
        port = 18000 + list(MODELS).index(mid)
        log = open(os.path.join(work, mid + ".log"), "w")
        srv = subprocess.Popen([server, "-m", m, "--mmproj", p, "--port", str(port), "-t", "4", "-c", "8192", "--no-webui"], stdout=log, stderr=log)
        for _ in range(600):
            try:
                urllib.request.urlopen(f"http://127.0.0.1:{port}/health", timeout=2)
                break
            except Exception:  # noqa: BLE001
                time.sleep(1)
        rows = []
        for item in qa:
            need = FIX.get(item["file"], item["answer"])
            t = time.time()
            try:
                a = ask(port, os.path.join(pics, item["file"]), item["question"])
            except Exception as e:  # noqa: BLE001
                a = f"ERROR {e}"
            s = time.time() - t
            rows.append({"file": item["file"], "kind": item["kind"], "q": item["question"], "answer": a, "ok": ok(a, need), "s": round(s, 1)})
            print(mid, item["file"], "✓" if rows[-1]["ok"] else "✗", f"{s:.1f}s", a.replace("\n", " ")[:90], flush=True)
        peak = peak_kb(srv.pid)
        srv.terminate()
        srv.wait()
        sizes = (os.path.getsize(m), os.path.getsize(p))
        results[mid] = {"repo": repo, "commit": commit, "files": [mf, pf], "bytes": sizes, "licence": lic, "download_s": round(dl),
                        "right": sum(r["ok"] for r in rows), "of": len(rows), "median_s": sorted(r["s"] for r in rows)[len(rows) // 2],
                        "peak_rss_mb": peak // 1024, "by_kind": {k: f"{sum(r['ok'] for r in rows if r['kind'] == k)}/{sum(1 for r in rows if r['kind'] == k)}" for k in ("en", "ar", "mix", "scene")},
                        "rows": rows}
        json.dump(results, open(out, "w"), ensure_ascii=False, indent=1)
        for f in (m, p):
            os.remove(f)  # disk is limited: one model at a time
        print("==", mid, results[mid]["right"], "/", len(rows), "median", results[mid]["median_s"], "s, peak", results[mid]["peak_rss_mb"], "MB", flush=True)


def regrade(out):
    """Grade the saved answers again with the current rules (no model run)."""
    res = json.load(open(out))
    qa = {q["file"]: q for q in json.load(open(os.path.join(os.path.dirname(os.path.abspath(out)), "pics", "qa.json")))}
    for v in res.values():
        for r in v["rows"]:
            r["ok"] = ok(r["answer"], FIX.get(r["file"], qa[r["file"]]["answer"]))
        v["right"] = sum(r["ok"] for r in v["rows"])
        v["by_kind"] = {k: f"{sum(r['ok'] for r in v['rows'] if r['kind'] == k)}/{sum(1 for r in v['rows'] if r['kind'] == k)}" for k in ("en", "ar", "mix", "scene")}
    json.dump(res, open(out, "w"), ensure_ascii=False, indent=1)
    return res


if __name__ == "__main__":
    if sys.argv[1:2] == ["--regrade"]:
        for k, v in regrade(sys.argv[2]).items():
            print(k, v["right"], v["by_kind"])
    else:
        main()
