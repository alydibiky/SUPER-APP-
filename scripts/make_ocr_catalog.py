"""Writes app/engine/catalog/ocr.json: the scanned-page reader's parts for the PX13 (Windows, Python 3.13), each pinned
to an exact version with its size and SHA-256 as PyPI and Hugging Face give them. Run it again to move to newer versions
on purpose (then measure again with test_ocr.py); the app itself never picks a version.

  python3 scripts/make_ocr_catalog.py            (needs the internet; reads PyPI's and Hugging Face's own lists)
"""
from __future__ import annotations

import json
import os
import urllib.request

PY = "cp313"
# (row, PyPI name, version): only MIT / BSD / Apache-2.0 parts. Left out on purpose: python-bidi (LGPL; ocr_line does its
# job), requests + its parts (certifi is MPL-2.0) and tqdm: RapidOCR uses them only to download models, and the pack has them.
WHEELS = [
    ("rapidocr", "rapidocr", "3.9.2"),
    ("opencv", "opencv-python-headless", "5.1.0.95"),
    ("onnxruntime", "onnxruntime", "1.32.0"),
    ("numpy", "numpy", "2.5.5"),
    ("pillow", "pillow", "13.0.0"),
    ("helpers", "pyclipper", "1.4.0"),
    ("helpers", "six", "1.17.0"),
    ("helpers", "shapely", "2.2.0"),
    ("helpers", "pyyaml", "6.0.4"),
    ("helpers", "omegaconf", "2.4.0"),
    ("helpers", "colorlog", "6.12.0"),
    ("helpers", "flatbuffers", "25.12.19"),
    ("helpers", "packaging", "26.4"),
    ("helpers", "protobuf", "7.36.2"),
]
MODEL_REPO = "PaddlePaddle/arabic_PP-OCRv5_mobile_rec_onnx"
MODEL_COMMIT = "14aaedcd75825982689ecf5cd64ab33ee083215a"
MODEL_FILES = [("inference.onnx", "models/arabic_PP-OCRv5_mobile_rec.onnx"), ("inference.yml", "models/inference.yml")]
ROWS = [
    ("rapidocr", "RapidOCR (the reader)", "Apache-2.0"),
    ("opencv", "OpenCV (picture tools)", "Apache-2.0"),
    ("onnxruntime", "ONNX Runtime (runs the models)", "MIT"),
    ("numpy", "NumPy (number arrays)", "BSD-3-Clause"),
    ("pillow", "Pillow (pictures)", "MIT-CMU"),
    ("helpers", "9 small helpers", "MIT / BSD / Apache-2.0"),
    ("model", "Arabic + English model (PP-OCRv5)", "Apache-2.0"),
]


def get(url: str):
    with urllib.request.urlopen(url, timeout=60) as r:
        return json.load(r)


def wheel_for(name: str, version: str) -> dict:
    j = get(f"https://pypi.org/pypi/{name}/{version}/json")
    ok = [u for u in j["urls"] if u["filename"].endswith(".whl") and (
        "win_amd64" in u["filename"] and (f"-{PY}-" in u["filename"] or "-abi3-" in u["filename"]) or u["filename"].endswith("-none-any.whl"))]
    if not ok:
        raise SystemExit(f"no Windows wheel for {name} {version}")
    u = sorted(ok, key=lambda u: "none-any" in u["filename"])[0]
    return {"file": u["filename"], "url": u["url"], "size": u["size"], "sha256": u["digests"]["sha256"], "uploaded": u["upload_time"][:10]}


def main() -> None:
    files = []
    for row, name, ver in WHEELS:
        w = wheel_for(name, ver)
        files.append({"row": row, "name": name, "version": ver, "save_as": "wheels/" + w["file"], "url": w["url"], "size": w["size"],
                      "sha256": w["sha256"], "uploaded": w["uploaded"]})
    tree = get(f"https://huggingface.co/api/models/{MODEL_REPO}/tree/{MODEL_COMMIT}")
    import hashlib
    for path, save_as in MODEL_FILES:
        t = next(x for x in tree if x["path"] == path)
        url = f"https://huggingface.co/{MODEL_REPO}/resolve/{MODEL_COMMIT}/{path}"
        sha = (t.get("lfs") or {}).get("oid")
        if not sha:  # a small file kept in git: its SHA-256 is worked out from its bytes
            with urllib.request.urlopen(url, timeout=60) as r:
                sha = hashlib.sha256(r.read()).hexdigest()
        files.append({"row": "model", "name": MODEL_REPO, "version": MODEL_COMMIT, "save_as": save_as, "url": url, "size": t["size"], "sha256": sha})
    total = sum(f["size"] for f in files)
    out = {
        "note": "The scanned-page reader (OCR-U4/U5, Ali's OK 2026-12-08), downloaded only after Ali says yes. Made by "
                "scripts/make_ocr_catalog.py from PyPI's and Hugging Face's own lists: exact versions, sizes and SHA-256. "
                "Windows (PX13), Python 3.13. Used by app/sidecar/library/library.py _ocr_engine (lib/ + models/).",
        "total": total,
        "rows": [{"id": i, "what": w, "licence": lic} for i, w, lic in ROWS],
        "files": files,
        "left_out": ["python-bidi (LGPL-3.0): ocr_line puts Arabic in reading order instead",
                     "requests, urllib3, idna, charset-normalizer, certifi (MPL-2.0), tqdm: only used by RapidOCR to download models; stand-ins in _ocr_engine"],
        "credits": "RapidOCR (RapidAI, Apache-2.0); PaddleOCR PP-OCRv5 Arabic model (PaddlePaddle, Apache-2.0); OpenCV (Apache-2.0); "
                   "ONNX Runtime (Microsoft, MIT); NumPy (BSD-3-Clause); Pillow (MIT-CMU).",
    }
    dest = os.path.join(os.path.dirname(__file__), "..", "app", "engine", "catalog", "ocr.json")
    with open(dest, "w", encoding="utf-8") as f:
        json.dump(out, f, indent=1, ensure_ascii=False)
        f.write("\n")
    print(total, "bytes in", len(files), "files")


if __name__ == "__main__":
    main()
