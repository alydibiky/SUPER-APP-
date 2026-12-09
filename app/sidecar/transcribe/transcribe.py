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
import re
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


def ask_engine(url: str, wav: bytes, language: str = "", model: str = "") -> str:
    b = "----superapp7f3a"
    parts = [f"--{b}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"piece.wav\"\r\nContent-Type: audio/wav\r\n\r\n".encode() + wav + b"\r\n"]
    if language:
        parts.append(f"--{b}\r\nContent-Disposition: form-data; name=\"language\"\r\n\r\n{language}\r\n".encode())
    if model:  # the app's engine runs several models: the router needs the name
        parts.append(f"--{b}\r\nContent-Disposition: form-data; name=\"model\"\r\n\r\n{model}\r\n".encode())
    body = b"".join(parts) + f"--{b}--\r\n".encode()
    req = urllib.request.Request(url.rstrip("/") + "/v1/audio/transcriptions", data=body,
                                 headers={"Content-Type": "multipart/form-data; boundary=" + b})
    return json.loads(urllib.request.urlopen(req, timeout=600).read()).get("text", "").strip()


SURE_MODEL = "speech"


def ask_chat(url: str, wav: bytes, model: str = SURE_MODEL) -> dict:
    """The app's way: the chat endpoint with the sound attached, so one call gives the text AND how sure the
    model was of each word (log-probabilities). Qwen3-ASR starts its answer with "language X<asr_text>"."""
    import base64
    body = {"model": model, "logprobs": True, "max_tokens": 400, "temperature": 0,
            "messages": [{"role": "user", "content": [{"type": "input_audio", "input_audio": {"data": base64.b64encode(wav).decode(), "format": "wav"}}]}]}
    req = urllib.request.Request(url.rstrip("/") + "/v1/chat/completions", data=json.dumps(body).encode(), headers={"Content-Type": "application/json"})
    c = json.loads(urllib.request.urlopen(req, timeout=600).read())["choices"][0]
    return sureness(c["message"].get("content") or "", (c.get("logprobs") or {}).get("content") or [])


def sureness(text: str, probs: list) -> dict:
    """The words' text without the model's "language X<asr_text>" start, and how sure it was: mean (average
    log-probability of the words' tokens), low (share of tokens under 50 %), least (the lowest), and doubt: the
    numbers of the words (text.split() order) the model gave under a WORD_SURE chance (N-E, Ali's OK 2026-12-08)."""
    k = text.find("<asr_text>")
    lang = text[:k].replace("language", "").strip() if k >= 0 else ""
    words = trim(text[k + len("<asr_text>"):] if k >= 0 else text)
    toks, seen, after = [], False, []
    for t in probs:  # only the tokens after <asr_text>
        if seen:
            toks.append(t.get("logprob", 0.0))
            after.append(t)
        elif "<asr_text>" in t.get("token", ""):
            seen = True
    if not seen:
        toks = [t.get("logprob", 0.0) for t in probs]
        after = list(probs)
    n = max(len(toks), 1)
    return {"text": words, "language": lang, "mean": round(sum(toks) / n, 4),
            "low": round(sum(1 for v in toks if v < math.log(0.5)) / n, 4), "least": round(min(toks), 4) if toks else 0.0,
            "doubt": doubted_words(words, after)}


# N-E (Ali's OK 2026-12-08): a word is coloured coral when the model gave it under a 42 % chance. Picked on FLEURS
# ar_eg dev 295 + en_us 150 clips, checked once on 300 + 150 other clips: 81 % of coloured words were really wrong,
# 6.5 % of good Arabic lines got one (docs/HELPER_NOTES.md, Task 14; sure_words.py measures it).
WORD_SURE = 0.42
_END = ("<|im_end|>", "</s>", "<|endoftext|>")
# What counts as a space between words: Unicode's White_Space list, the same in Rust (split_whitespace) and on the
# screen (lineText.ts SPACES). Python's own split() also splits on 4 control marks (\x1c-\x1f) and the screen's \s
# on U+FEFF, so each side writes the list out: a word number then means the same word everywhere.
SPACES = "\t\n\x0b\x0c\r \x85\xa0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000"
_WORD = re.compile(f"[^{SPACES}]+")
_LEAD = re.compile(f"^[{SPACES}]+")
_EDGE = re.compile(f"^[{SPACES}]+|[{SPACES}]+$")


def trim(text: str) -> str:
    """Spaces off both ends, by the same list (Python's strip() would also cut a \x1c the other sides keep)."""
    return _EDGE.sub("", text)


def split_words(text: str) -> list:
    return _WORD.findall(text)


def doubted_words(words: str, toks: list) -> list:
    """Numbers of the words in split_words(words) the model doubted. The tokens are laid over the text letter by letter, so
    a word is doubted when any of its letters came from a token under WORD_SURE. A word with no letter or digit
    (a lone comma) is never coloured. Tokens that don't match the text are skipped: never guessed."""
    spans = [m.span() for m in _WORD.finditer(words)]  # (start, end) of each word in words
    low = [False] * len(words)
    full, at = "".join(t.get("token", "") for t in toks if t.get("token", "") not in _END), 0
    lead = len(full) - len(_LEAD.sub("", full))  # the text was trimmed: the tokens' first spaces are not in it
    if trim(full) != words:
        return []  # the tokens are not this text (cut or changed): colour nothing rather than the wrong word
    at = -lead
    for t in toks:
        tok = t.get("token", "")
        if tok in _END:
            continue
        if t.get("logprob", 0.0) < math.log(WORD_SURE):
            for j in range(max(at, 0), min(at + len(tok), len(words))):
                low[j] = True
        at += len(tok)
    return [i for i, (a, b) in enumerate(spans) if any(low[a:b]) and any(ch.isalnum() for ch in words[a:b])]


# A line is "not sure" (shown in coral with ▶) when the model's own word scores are low: mean = average log-chance of
# its tokens, low = share of tokens it gave under a 50 % chance. Calibrated 2026-12-08 on FLEURS ar_eg + en_us test
# clips with the real speech model (asr_eval.py "chat:"): 150 tune + 150 held-out per language; bad = WER ≥ 30 %,
# good = WER ≤ 5 %. Held-out: bad lines caught 1/9 → 9/9, good lines flagged 0 % → 10.3 % (Arabic 19.7 %, English
# 3.1 %). Was -0.35 / 0.12, which caught almost nothing. Numbers: docs/HELPER_NOTES.md, Task 1.
# Re-checked the same day on more clips (sure_runs.py + sure_check.py: Arabic 700 train + 428 test, English 300):
# Arabic held-out bad caught 26/27, good flagged 23/195 = 11.8 %; English good flagged 3.1 %. No two-number rule
# flags fewer good lines without missing a bad one (best: 6.2 % flagged but 25/27 caught), so these stay.
SURE_MEAN = -0.06
SURE_LOW = 0.04
# N-E (Ali's OK 2026-12-08, U2): Arabic gets its own line rule, measured in Tasks 9 and 14 (held-out Arabic: good
# lines with an edge 14.5 % → 5.1 %, wrong lines 19/19 → 18/19). Other languages keep the rule above.
SURE_AR = (-0.07, 0.04)


def is_arabic(r: dict) -> bool:
    lang = (r.get("language") or "").strip().lower()
    if lang:
        return lang.startswith("arab")
    return any("\u0600" <= ch <= "\u06ff" for ch in r.get("text") or "")


def is_sure(r: dict) -> bool:
    """False → the line gets a thin coral edge (check the whole line)."""
    mean, low = SURE_AR if is_arabic(r) else (SURE_MEAN, SURE_LOW)
    return r.get("mean", 0.0) >= mean and r.get("low", 0.0) <= low


# JS3 (Ali's OK U1–U7, 2026-12-09): Jais-ASR writes Arabic notes, Qwen3-ASR English ones. Jais starts every text
# with a dialect tag ("[EG] …", "[msa] …"): it is taken off the text (not speech) and kept as the note's label (U3).
# spaces and invisible direction marks (U+200E/200F, U+061C, U+2066–2069) around the tag go with it
_TAG = re.compile(r"^[\s\u200e\u200f\u061c\u2066-\u2069]*\[([A-Za-z][A-Za-z_-]{1,11})\][\s\u200e\u200f\u061c\u2066-\u2069]*")
DIALECTS = {"eg": "egyptian", "egy": "egyptian", "msa": "formal"}


def split_tag(text: str) -> tuple:
    """("[EG] الونش جاهز") → ("egyptian", "الونش جاهز"); text without a tag → ("", text)."""
    m = _TAG.match(text or "")
    if not m or m.group(1) == "IFM-NoTranscript":
        return "", text
    tag = m.group(1).lower()
    return DIALECTS.get(tag, tag), text[m.end():]


def untag(r: dict) -> dict:
    """A Jais answer: the tag off the text, the label kept, the doubted words' numbers moved to match (U3, U5)."""
    if not isinstance(r, dict):
        r = {"text": r}
    dialect, rest = split_tag(r.get("text") or "")
    if not dialect:
        return r
    gone = len(split_words(r["text"])) - len(split_words(rest))
    return {**r, "text": rest, "dialect": dialect, "doubt": [i - gone for i in r.get("doubt", []) if i >= gone]}


def is_arabic(r) -> bool:
    """U2: what the first seconds say. Qwen3-ASR names the language ("Arabic"); without a name, Arabic letters decide."""
    lang = (r.get("language", "") if isinstance(r, dict) else "").lower()
    if lang:
        return "arab" in lang
    # words, not letters (a short Arabic word beside a long English one is still half the note); a tie is Arabic (U2)
    words = split_words(r.get("text", "") if isinstance(r, dict) else str(r))
    ar = sum(1 for w in words if any("\u0600" <= c <= "\u06ff" for c in w))
    en = sum(1 for w in words if any(c.isascii() and c.isalpha() for c in w) and not any("\u0600" <= c <= "\u06ff" for c in w))
    return ar > 0 and ar >= en


def two_models(ask_qwen, ask_jais):
    """U1/U2: one ask() for a whole recording. The first piece is heard by Qwen3-ASR; if it is Arabic (a note mixing
    Arabic and English counts as Arabic), that piece and every later one are written by Jais-ASR, else by Qwen3-ASR.
    Each answer says which model wrote it."""
    chosen = {}

    def ask(wav, language):
        if "model" not in chosen:
            first = ask_qwen(wav, language)
            if not is_arabic(first):
                chosen["model"] = "qwen"
                return {**(first if isinstance(first, dict) else {"text": first}), "model": "qwen"}
            chosen["model"] = "jais"
        if chosen["model"] == "jais":
            return {**untag(ask_jais(wav, language)), "model": "jais"}
        r = ask_qwen(wav, language)
        return {**(r if isinstance(r, dict) else {"text": r}), "model": "qwen"}
    return ask


def transcribe(data: bytes, ask, language: str = "", on_piece=None) -> dict:
    """ask(wav_bytes, language) → text, or a dict from ask_chat (text + how sure). Returns the pieces with their
    times; on_piece(piece, done_seconds, total_seconds) hears each piece as soon as it is written."""
    x = read_wav(data)
    total = round(len(x) / RATE, 2)
    pieces = []
    for a, b in cut_points(x):
        r = ask(wav_bytes(x[int(a * RATE):int(b * RATE)]), language)
        if not isinstance(r, dict):
            r = {"text": r}
        text = trim(r.get("text") or "")
        if text and text != "[IFM-NoTranscript]":
            p = {"start": a, "end": b, "text": text}
            if "mean" in r:
                p["sure"] = is_sure(r)
                p["language"] = r.get("language", "")
                p["doubt"] = [i for i in r.get("doubt", []) if i < len(split_words(text))]
            for k in ("model", "dialect"):
                if r.get(k):
                    p[k] = r[k]
            pieces.append(p)
            if on_piece:
                on_piece(p, b, total)
        elif on_piece:
            on_piece(None, b, total)
    out = {"seconds": total, "pieces": pieces, "text": "\n".join(p["text"] for p in pieces)}
    models = [p["model"] for p in pieces if p.get("model")]
    if models:
        out["model"] = models[0]
    dialects = [p["dialect"] for p in pieces if p.get("dialect")]
    if dialects:
        out["dialect"] = max(set(dialects), key=dialects.count)  # the note's label: its most common dialect
    return out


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
        url, model = spec["engine"], spec.get("model", SURE_MODEL)
        ask = (lambda w, lang: ask_chat(url, w, model)) if spec.get("sure", True) else (lambda w, lang: ask_engine(url, w, lang))
        if spec.get("jais"):  # JS3: Jais-ASR's own engine (the patched one), for Arabic notes
            jurl = spec["jais"]
            ask = two_models(ask, lambda w, lang: ask_chat(jurl, w, "jais"))
        say = None
        if spec.get("progress"):
            def say(p, done, total):
                print(json.dumps({"progress": {"piece": p, "done_s": round(done, 2), "total_s": total}}, ensure_ascii=False), flush=True)
        return transcribe(open(spec["path"], "rb").read(), ask, spec.get("language", ""), say)
    if spec.get("op") == "srt":
        return {"srt": srt(spec.get("pieces", []))}
    return {"error": "unknown_op"}


if __name__ == "__main__":
    print(json.dumps(run(json.load(sys.stdin)), ensure_ascii=False))
