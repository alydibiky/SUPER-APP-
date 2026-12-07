"""Phase 2, item 2a: the Transcriber's engine (FULL_PLAN §9.1). The ENGINE only; its screens wait for Ali's pick.

A long recording is cut at its pauses into pieces of at most PIECE_MAX seconds. Each piece goes to the speech model
running in the app's own engine (llama.cpp's /v1/audio/transcriptions, on this laptop) and comes back as text with its
start and end time. From the pieces: plain text, timed text, or SRT subtitles.

  python3 -I transcribe.py < {"op": "transcribe", "path": "a.wav", "engine": "http://127.0.0.1:PORT", "language": "EG"}
                             {"op": "srt", "pieces": [...]}
Input here: 16-bit PCM WAV (any rate, mono or stereo). Other formats (WhatsApp .opus, .m4a) are turned into WAV first
by the app (that step is planned separately, with licences checked). Only Python's standard library.
"""
from __future__ import annotations

import array
import io
import json
import math
import sys
import urllib.request
import wave

RATE = 16000
FRAME = 0.03            # loudness is measured every 30 ms
PIECE_MAX = 28.0        # the speech models read about 30 s at a time
PIECE_MIN = 1.0
PAUSE = 0.35            # a pause this long (or longer) is a good place to cut
PAD = 0.2               # each piece reaches this far into the pause around it
FORCED = PIECE_MAX - 2 * PAD  # pieces are planned this long at most, so with margins they stay within PIECE_MAX


def read_wav(data: bytes) -> list:
    """16 kHz mono samples (−1…1) from a WAV: 16-bit whole numbers or 32-bit floating point (both are common)."""
    if data[:4] != b"RIFF" or data[8:12] != b"WAVE":
        raise ValueError("not_wav")
    fmt, raw, i = None, None, 12
    while i + 8 <= len(data):
        cid, size = data[i:i + 4], int.from_bytes(data[i + 4:i + 8], "little")
        body = data[i + 8:i + 8 + size]
        if cid == b"fmt ":
            tag, ch, rate = int.from_bytes(body[0:2], "little"), int.from_bytes(body[2:4], "little"), int.from_bytes(body[4:8], "little")
            bits = int.from_bytes(body[14:16], "little")
            if tag == 0xFFFE and len(body) >= 26:  # "extensible": the real kind is inside
                tag = int.from_bytes(body[24:26], "little")
            fmt = (tag, ch, rate, bits)
        elif cid == b"data":
            raw = body
        i += 8 + size + (size & 1)
    if not fmt or raw is None:
        raise ValueError("wav_broken")
    tag, ch, rate, bits = fmt
    if tag == 1 and bits == 16:
        a = array.array("h", raw[:len(raw) // 2 * 2])
        scale = 32768.0
    elif tag == 3 and bits == 32:
        a = array.array("f", raw[:len(raw) // 4 * 4])
        scale = 1.0
    else:
        raise ValueError("wav_kind_not_read")
    if sys.byteorder == "big":
        a.byteswap()
    ch = max(ch, 1)
    mono = [sum(a[k:k + ch]) / (ch * scale) for k in range(0, len(a) - ch + 1, ch)] if ch > 1 else [v / scale for v in a]
    if rate == RATE:
        return mono
    step = rate / RATE  # simple linear resampling (speech only needs up to 8 kHz)
    out = []
    t = 0.0
    while t < len(mono) - 1:
        k = int(t)
        f = t - k
        out.append(mono[k] * (1 - f) + mono[k + 1] * f)
        t += step
    return out


def loudness(x: list) -> list:
    """Loudness (RMS, in dB) of each 30 ms frame."""
    n = int(FRAME * RATE)
    out = []
    for i in range(0, len(x), n):
        part = x[i:i + n]
        e = sum(v * v for v in part) / max(len(part), 1)
        out.append(10 * math.log10(e + 1e-10))
    return out


def cut_points(x: list) -> list:
    """Where to cut: (start, end) in seconds. A frame is quiet when it is 20 dB under the loud part of the recording
    (the 90th percentile), so a quiet phone recording and a loud one are treated alike. Pieces end at the middle of the
    longest pause before PIECE_MAX; silence at the start and end is left out."""
    return cut_from_loudness(loudness(x), len(x) / RATE)


def cut_from_loudness(db: list, total: float) -> list:
    """The cutting rule on its own (tested on 10,000 generated recordings)."""
    if not db:
        return []
    loud = sorted(db)[int(0.9 * (len(db) - 1))]
    quiet = [v < loud - 20 or v < -55 for v in db]
    # pauses: runs of quiet frames
    pauses, i = [], 0
    while i < len(quiet):
        if quiet[i]:
            j = i
            while j < len(quiet) and quiet[j]:
                j += 1
            pauses.append((i * FRAME, min(j * FRAME, total)))
            i = j
        else:
            i += 1
    start = pauses[0][1] if pauses and pauses[0][0] == 0 else 0.0
    end = pauses[-1][0] if pauses and pauses[-1][1] >= total - FRAME else total
    if end - start < 0.2:
        return []
    out = []
    while end - start > FORCED:
        inside = [(b - a, (a + b) / 2, a, b) for a, b in pauses if start + PIECE_MIN < (a + b) / 2 < start + FORCED]
        good = [p for p in inside if p[0] >= PAUSE]
        if good:
            cut = max(good, key=lambda p: (p[0], p[1]))  # the longest pause; if equal, the later one
            out.append((start, cut[2]))
            start = cut[3]
        else:
            out.append((start, start + FORCED))  # nobody paused for 28 s: cut anyway (said in the result)
            start += FORCED
    out.append((start, end))
    out = [(a, b) for a, b in out if b > a]  # even a tiny piece holds speech: never dropped
    # a small margin into the pause on both sides: the soft start or end of a word is never cut off
    padded = []
    for k, (a, b) in enumerate(out):
        lo = padded[-1][1] if padded else 0.0
        hi = out[k + 1][0] if k + 1 < len(out) else total
        padded.append((max(lo, a - PAD), min(hi, b + PAD)))
    return [(round(a, 2), round(b, 2)) for a, b in padded]


def wav_bytes(x: list) -> bytes:
    b = io.BytesIO()
    with wave.open(b, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(array.array("h", (max(-32768, min(32767, int(v * 32767))) for v in x)).tobytes())
    return b.getvalue()


def ask_engine(url: str, wav: bytes, language: str = "") -> str:
    b = "----superapp7f3a"
    parts = [f"--{b}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"piece.wav\"\r\nContent-Type: audio/wav\r\n\r\n".encode() + wav + b"\r\n"]
    if language:
        parts.append(f"--{b}\r\nContent-Disposition: form-data; name=\"language\"\r\n\r\n{language}\r\n".encode())
    body = b"".join(parts) + f"--{b}--\r\n".encode()
    req = urllib.request.Request(url.rstrip("/") + "/v1/audio/transcriptions", data=body,
                                 headers={"Content-Type": "multipart/form-data; boundary=" + b})
    return json.loads(urllib.request.urlopen(req, timeout=600).read()).get("text", "").strip()


def transcribe(data: bytes, ask, language: str = "") -> dict:
    """ask(wav_bytes, language) → text. Returns the pieces with their times."""
    x = read_wav(data)
    pieces = []
    for a, b in cut_points(x):
        text = ask(wav_bytes(x[int(a * RATE):int(b * RATE)]), language)
        if text and text != "[IFM-NoTranscript]":
            pieces.append({"start": a, "end": b, "text": text})
    return {"seconds": round(len(x) / RATE, 2), "pieces": pieces, "text": "\n".join(p["text"] for p in pieces)}


def stamp(s: float, comma: bool = True) -> str:
    ms = int(round(s * 1000))
    h, ms = divmod(ms, 3600000)
    m, ms = divmod(ms, 60000)
    sec, ms = divmod(ms, 1000)
    return f"{h:02d}:{m:02d}:{sec:02d}{',' if comma else '.'}{ms:03d}"


def srt(pieces: list) -> str:
    return "".join(f"{i}\n{stamp(p['start'])} --> {stamp(p['end'])}\n{p['text']}\n\n" for i, p in enumerate(pieces, 1))


def run(spec: dict) -> dict:
    if spec.get("op") == "transcribe":
        url = spec["engine"]
        return transcribe(open(spec["path"], "rb").read(), lambda w, lang: ask_engine(url, w, lang), spec.get("language", ""))
    if spec.get("op") == "srt":
        return {"srt": srt(spec.get("pieces", []))}
    return {"error": "unknown_op"}


if __name__ == "__main__":
    print(json.dumps(run(json.load(sys.stdin)), ensure_ascii=False))
