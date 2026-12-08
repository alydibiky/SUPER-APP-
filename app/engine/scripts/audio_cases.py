"""Makes the Opus test cases for tests/audio.rs (Transcriber, TR-U11): voice notes like WhatsApp's and many
other shapes, encoded by the reference Opus library (libopus, through ffmpeg) and decoded by it too.
The Rust test decodes the same files with our reader and compares, sample by sample.

  python3 -I scripts/audio_cases.py <out_dir> <first_seed> <count> [speech_wav_dir]

ffmpeg is a TEST TOOL only (used here, on the build server); it is not part of the app.
Each case: <seed>.opus, <seed>.ref (48 kHz float32, one channel = the channels' average), <seed>.json.
"""
import json, math, os, random, struct, subprocess, sys, wave
from multiprocessing import Pool

RATES = [8000, 12000, 16000, 22050, 24000, 44100, 48000]
APPS = ["voip", "audio", "lowdelay"]
FRAMES = [2.5, 5, 10, 20, 40, 60]
SPEECH = []


def speech_clip(r, n, rate):
    if not SPEECH:
        return None
    p = r.choice(SPEECH)
    with wave.open(p) as w:
        x = struct.unpack(f"<{w.getnframes()}h", w.readframes(w.getnframes()))
        src = w.getframerate()
    start = r.randrange(0, max(1, len(x) - int(n * src / rate)))
    step = src / rate
    return [x[min(len(x) - 1, start + int(i * step))] / 32768 for i in range(n)]


def signal(r, n, rate, kind):
    if kind == "speech":
        s = speech_clip(r, n, rate)
        if s is not None:
            return s
        kind = "tones"
    if kind == "silence":
        return [0.0] * n
    if kind == "noise":
        a = r.uniform(0.01, 0.5)
        return [r.gauss(0, a) for _ in range(n)]
    if kind == "tones":
        fs = [r.uniform(80, min(7000, rate / 2 - 100)) for _ in range(r.randint(1, 4))]
        a = r.uniform(0.05, 0.9) / len(fs)
        return [sum(a * math.sin(2 * math.pi * f * i / rate) for f in fs) for i in range(n)]
    # mix: speech-like bursts with pauses
    out = []
    while len(out) < n:
        k = r.randint(int(0.05 * rate), int(0.6 * rate))
        sub = signal(r, k, rate, r.choice(["speech", "tones", "noise", "silence"]))
        out += sub
    return out[:n]


def make(args):
    out, seed = args
    r = random.Random(seed)
    hard = r.random() < 0.4
    rate = r.choice(RATES)
    ch = 1 if r.random() < 0.7 else 2
    whatsapp = r.random() < 0.3  # WhatsApp: 16 kHz mono, about 16 kbps, 20 ms (some apps 60 ms)
    if whatsapp:
        rate, ch = 16000, 1
    dur = r.choice([r.uniform(0.02, 0.5), r.uniform(0.5, 3.0), r.uniform(3.0, 6.0)]) if hard else r.uniform(0.5, 4.0)
    n = max(1, int(dur * rate))
    kinds = [r.choice(["speech", "speech", "mix", "tones", "noise", "silence"]) for _ in range(ch)]
    chans = [signal(r, n, rate, k) for k in kinds]
    shape = []
    if hard:
        h = r.choice(["loud", "dc", "opposite", "lead_silence", "quiet", "cut"])
        shape.append(h)
        if h == "loud":
            chans = [[max(-1, min(1, v * 8)) for v in c] for c in chans]
        elif h == "dc":
            d = r.uniform(-0.3, 0.3)
            chans = [[max(-1, min(1, v + d)) for v in c] for c in chans]
        elif h == "opposite" and ch == 2:
            chans[1] = [-v for v in chans[0]]
        elif h == "lead_silence":
            k = int(r.uniform(0.2, 2.0) * rate)
            chans = [[0.0] * k + c for c in chans]
        elif h == "quiet":
            chans = [[v * 0.002 for v in c] for c in chans]
    n = len(chans[0])
    pcm = b"".join(struct.pack("<" + "h" * ch, *[int(max(-1, min(1, c[i])) * 32767) for c in chans]) for i in range(n))
    app = "voip" if whatsapp else r.choice(APPS)
    frame = r.choice([20, 20, 60]) if whatsapp else r.choice(FRAMES)
    br = r.choice([12, 16, 24]) if whatsapp else r.choice([6, 8, 12, 16, 24, 32, 48, 64, 96, 128])
    vbr = r.choice(["on", "off", "constrained"])
    comp = r.randint(0, 10)
    fec = r.random() < 0.2
    base = os.path.join(out, str(seed))
    cmd = ["ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", str(rate), "-ac", str(ch), "-i", "-",
           "-c:a", "libopus", "-application", app, "-frame_duration", str(frame), "-b:a", f"{br}k",
           "-vbr", vbr, "-compression_level", str(comp)]
    if fec:
        cmd += ["-fec", "1", "-packet_loss", "10"]
    cmd += [base + ".opus"]
    subprocess.run(cmd, input=pcm, check=True)
    cut = "cut" in shape
    if cut:  # a file cut short: keep a random part of it (not the header pages)
        b = open(base + ".opus", "rb").read()
        k = r.randint(min(len(b), 200), len(b) - 1) if len(b) > 201 else len(b)
        open(base + ".opus", "wb").write(b[:k])
    # the reference: libopus decodes at 48 kHz (its own rate) in floating point (ffmpeg's default is 16-bit,
    # which rounds and clips loud sound: that made 34 of 200 first cases differ), channels kept, then averaged here
    ref = subprocess.run(["ffmpeg", "-v", "error", "-c:a", "libopus", "-request_sample_fmt", "flt", "-i", base + ".opus", "-f", "f32le", "-ar", "48000",
                          "-ac", str(ch), "-"], capture_output=True)
    v = struct.unpack(f"<{len(ref.stdout) // 4}f", ref.stdout[: len(ref.stdout) // 4 * 4])
    mono = v if ch == 1 else [(v[i] + v[i + 1]) * 0.5 for i in range(0, len(v) - 1, 2)]
    with open(base + ".ref", "wb") as f:
        f.write(struct.pack(f"<{len(mono)}f", *mono))
    meta = {"seed": seed, "rate": rate, "ch": ch, "app": app, "frame": frame, "kbps": br, "vbr": vbr, "fec": fec, "whatsapp": whatsapp,
            "kinds": kinds, "hard": hard, "shape": shape, "cut": cut, "seconds": round(n / rate, 3),
            "ref_ok": ref.returncode == 0}
    json.dump(meta, open(base + ".json", "w"))
    return seed


if __name__ == "__main__":
    out, first, count = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    if len(sys.argv) > 4:
        for root, _, fs in os.walk(sys.argv[4]):
            for f in fs:
                if f.endswith(".wav"):
                    try:  # 16-bit WAVs only (the speech source); others are skipped
                        with wave.open(os.path.join(root, f)) as w:
                            if w.getsampwidth() == 2 and w.getnchannels() == 1:
                                SPEECH.append(os.path.join(root, f))
                    except (wave.Error, EOFError):
                        pass
        SPEECH.sort()
        print("speech files", len(SPEECH), flush=True)
    os.makedirs(out, exist_ok=True)
    with Pool(4) as p:
        for k, _ in enumerate(p.imap_unordered(make, [(out, s) for s in range(first, first + count)], chunksize=8)):
            if k % 1000 == 0:
                print(k, flush=True)
    print("done", count)
