"""Speaker names for the Transcriber (TR-U6): "who spoke when", on the laptop, then each transcript line gets a name.

  diarize(wav_path, num_speakers=None) -> [{"start", "end", "speaker": "Speaker 1"}, ...]   (needs the speaker pack)
  assign(lines, turns) -> the same lines, each with "speaker": the one who talks most during it, or "" for nobody

The speaker pack (about 35 MB, downloaded only after Ali says yes; see app/engine/catalog/speakers.json):
  sherpa-onnx (Apache-2.0) runs two small models:
  - pyannote segmentation-3.0, as converted to ONNX by sherpa-onnx (MIT): finds where a voice starts and stops;
  - 3D-Speaker CAM++ (credited in About): turns a few seconds of a voice into a "voice fingerprint" (embedding),
    and voices whose fingerprints are close get the same name.
Idea from the sherpa-onnx example python-api-examples/offline-speaker-diarization.py (Apache-2.0).
"""
from __future__ import annotations

import math
import os

MIN_ON = 0.3     # a voice shorter than this is ignored (a cough, a click)
MIN_OFF = 0.5    # a pause shorter than this does not split one person's turn
THRESHOLD = 0.5  # how different two fingerprints must be to count as two people (used when the count is unknown)


def _num(v) -> float:
    """A time in seconds, or NaN for anything that isn't one (None, text, inf)."""
    try:
        f = float(v)
    except (TypeError, ValueError):
        return math.nan
    return f if math.isfinite(f) else math.nan


def assign(lines: list, turns: list) -> list:
    """Each line {start, end, text} gets the speaker with the most overlap in time, summed over all of that speaker's
    turns. Rules (checked by test_speakers.py on 10,000 hard cases):
    - lines keep their order and all their keys; only "speaker" is added (input lists are not changed);
    - a line or turn with start > end is read the other way round; one without real times gets / gives nobody;
    - turns that only touch a line's edge (no shared time) don't count; zero-length turns never count;
    - a zero-length line takes the speaker talking at that moment (turn start <= t < turn end);
    - a tie goes to the speaker whose overlapping turn started first, then by name; nobody → "".
    """
    ts = []
    for t in turns or []:
        a, b, who = _num(t.get("start")), _num(t.get("end")), t.get("speaker") or ""
        if math.isnan(a) or math.isnan(b) or not who:
            continue
        a, b = min(a, b), max(a, b)
        if b > a:
            ts.append((a, b, str(who)))
    ts.sort()
    out = []
    for line in lines or []:
        a, b = _num(line.get("start")), _num(line.get("end"))
        best = ""
        if not (math.isnan(a) or math.isnan(b)):
            a, b = min(a, b), max(a, b)
            got, first = {}, {}
            for s, e, who in ts:
                if s > b or (s == b and b > a):
                    break  # turns are sorted by start: none after this can overlap
                share = (min(b, e) - max(a, s)) if b > a else (1.0 if s <= a < e else 0.0)
                if share > 0:
                    got[who] = got.get(who, 0.0) + share
                    first.setdefault(who, s)
            if got:
                best = min(got, key=lambda w: (-round(got[w], 9), first[w], w))
        out.append({**line, "speaker": best})
    return out


def diarize(wav_path: str, num_speakers: int | None = None, models: str | None = None) -> list:
    """Who spoke when in a recording (16 kHz mono WAV is best; others are read by transcribe.read_wav).
    models: the speaker pack folder (default $SPEAKERS_MODELS). num_speakers: give it when known, else it is guessed.
    Returns turns sorted by time with names "Speaker 1", "Speaker 2"… in the order the voices first appear."""
    import sherpa_onnx  # only present once the speaker pack is installed
    from transcribe import read_wav

    d = models or os.environ.get("SPEAKERS_MODELS", "")
    seg, emb = os.path.join(d, "segmentation.onnx"), os.path.join(d, "embedding.onnx")
    for p in (seg, emb):
        if not os.path.isfile(p):
            raise FileNotFoundError("speaker pack not installed: " + p)
    cfg = sherpa_onnx.OfflineSpeakerDiarizationConfig(
        segmentation=sherpa_onnx.OfflineSpeakerSegmentationModelConfig(
            pyannote=sherpa_onnx.OfflineSpeakerSegmentationPyannoteModelConfig(model=seg)),
        embedding=sherpa_onnx.SpeakerEmbeddingExtractorConfig(model=emb),
        clustering=sherpa_onnx.FastClusteringConfig(
            num_clusters=int(num_speakers) if num_speakers and int(num_speakers) > 0 else -1, threshold=THRESHOLD),
        min_duration_on=MIN_ON, min_duration_off=MIN_OFF)
    if not cfg.validate():
        raise ValueError("speaker pack files are not usable")
    sd = sherpa_onnx.OfflineSpeakerDiarization(cfg)
    with open(wav_path, "rb") as f:
        x = read_wav(f.read())  # 16 kHz, the rate both models expect
    try:  # numpy is not in the app's Python (it would add ~13 MB); the binding also takes a plain list
        import numpy as np
        x = np.array(x, dtype=np.float32)
    except ImportError:
        pass
    names, out = {}, []
    for r in sd.process(x).sort_by_start_time():
        who = names.setdefault(r.speaker, f"Speaker {len(names) + 1}")
        out.append({"start": round(r.start, 3), "end": round(r.end, 3), "speaker": who})
    return out


def der(truth: list, guess: list, step: float = 0.01, collar: float = 0.0) -> dict:
    """Diarization error rate, measured on 10 ms steps: (missed speech + false speech + wrong speaker) / speech,
    with guessed names matched to true names in the way that gives the fewest errors. Overlapping speech is counted
    per frame by its first speaker (FLEURS mixtures have none). collar: seconds around every true start/end that are
    not scored (the usual 0.25 s: nobody agrees on the exact 10 ms a voice starts). "match" = true name → guessed name."""
    from itertools import permutations

    def frames(turns):
        end = max([t["end"] for t in turns] + [0.0])
        f = [None] * (int(end / step) + 2)
        for t in turns:
            for i in range(int(round(t["start"] / step)), int(round(t["end"] / step))):
                if f[i] is None:
                    f[i] = t["speaker"]
        return f
    a, b = frames(truth), frames(guess)
    n = max(len(a), len(b))
    a, b = a + [None] * (n - len(a)), b + [None] * (n - len(b))
    if collar > 0:
        skip = set()
        for t in truth:
            for edge in (t["start"], t["end"]):
                skip.update(range(max(0, int(round((edge - collar) / step))), min(n, int(round((edge + collar) / step)))))
        keep = [i for i in range(n) if i not in skip]
        a, b = [a[i] for i in keep], [b[i] for i in keep]
    speech = sum(1 for x in a if x is not None)
    miss = sum(1 for x, y in zip(a, b) if x is not None and y is None)
    false = sum(1 for x, y in zip(a, b) if x is None and y is not None)
    tn, gn = sorted({x for x in a if x}), sorted({y for y in b if y})
    pad = gn + [None] * max(0, len(tn) - len(gn))
    best, match = None, {}
    for perm in permutations(pad, len(tn)) if len(pad) <= 8 else [tuple(pad[:len(tn)])]:
        m = dict(zip(tn, perm))
        wrong = sum(1 for x, y in zip(a, b) if x is not None and y is not None and m.get(x) != y)
        if best is None or wrong < best:
            best, match = wrong, m
    best = best or 0
    return {"der": round((miss + false + best) / max(speech, 1), 4), "missed": miss, "false": false, "confused": best,
            "speech_s": round(speech * step, 2), "true_speakers": len(tn), "found_speakers": len(gn), "match": match}


# ---------- how the app calls this (src-tauri/src/speaker_pack.rs, transcriber_app.rs) ----------

def install(wheels: list, site: str) -> dict:
    """The speaker pack's Python parts (wheels, already checked by SHA-256 in Rust) unpacked into the app's own
    folder `site` (a wheel is a zip; nothing is installed into Windows or the app's Python itself). Unpacked into a
    new folder first and swapped in at the end, so a half unpack is never used. Same safe unzip as chat exports."""
    import shutil
    from chat_export import safe_unzip
    tmp = site.rstrip("/\\") + ".new"
    shutil.rmtree(tmp, ignore_errors=True)
    os.makedirs(tmp, exist_ok=True)
    for w in wheels:
        safe_unzip(w, tmp)
    if not os.path.isfile(os.path.join(tmp, "sherpa_onnx", "__init__.py")):
        shutil.rmtree(tmp, ignore_errors=True)
        return {"error": "pack_broken"}
    shutil.rmtree(site, ignore_errors=True)
    os.replace(tmp, site)
    return {"ok": True}


def name(spec: dict) -> dict:
    """{"wav", "lines", "site", "models", "num_speakers"?} → {"lines": each with "speaker", "turns", "speakers": n}.
    The lines' text and times are never changed; only "speaker" is set."""
    import sys
    site = spec.get("site") or ""
    if site and site not in sys.path:
        sys.path.insert(0, site)
    try:
        turns = diarize(spec["wav"], spec.get("num_speakers"), spec.get("models"))
    except (ImportError, FileNotFoundError):
        return {"error": "no_pack"}
    except Exception as e:  # noqa: BLE001 - said as a short code; the text is kept without names
        return {"error": "names_failed", "why": str(e)[:200]}
    lines = assign(spec.get("lines") or [], turns)
    return {"lines": lines, "turns": turns, "speakers": len({t["speaker"] for t in turns})}


if __name__ == "__main__":
    import json
    import sys
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    s = json.load(sys.stdin)
    if s.get("op") == "install":
        print(json.dumps(install(s.get("wheels") or [], s["site"])))
    elif s.get("op") == "name":
        print(json.dumps(name(s), ensure_ascii=False))
    else:
        print(json.dumps({"error": "unknown_op"}))
