"""Resumable per-clip run: every clip's text, its correct text, WER and every token's log-probability (so new
'not sure' rules can be tried later without running the model again).
usage: python3 -I sure_runs.py URL TSV AUDIO_DIR N SEED OUT.jsonl
SURE_CONTEXT=<text> (optional): a hint given to the model before the audio (Qwen3-ASR "context"), to measure if it helps."""
import base64, json, os, random, sys, time, urllib.request
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from asr_eval import load, score  # the same cleaning and scoring as every earlier measurement
url, tsv, audio, n, seed, out = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5]), sys.argv[6]
rows = load(tsv); random.Random(seed).shuffle(rows); rows = rows[:n]
done = set()
if os.path.exists(out):
    for l in open(out): done.add(json.loads(l)["i"])
with open(out, "a") as fo:
    for i, (f, ref) in enumerate(rows):
        if i in done: continue
        t = time.time()
        wav = open(os.path.join(audio, f), "rb").read()
        body = {"model": "speech", "logprobs": True, "max_tokens": 400, "temperature": 0,
                "messages": ([{"role": "system", "content": os.environ["SURE_CONTEXT"]}] if os.environ.get("SURE_CONTEXT") else []) + [{"role": "user", "content": [{"type": "input_audio", "input_audio": {"data": base64.b64encode(wav).decode(), "format": "wav"}}]}]}
        req = urllib.request.Request(url + "/v1/chat/completions", data=json.dumps(body).encode(), headers={"Content-Type": "application/json"})
        try:
            c = json.loads(urllib.request.urlopen(req, timeout=900).read())["choices"][0]
        except Exception as e:
            print("error", i, e, flush=True); continue
        text = c["message"].get("content") or ""
        toks = [[x.get("token", ""), round(x.get("logprob", 0.0), 5)] for x in (c.get("logprobs") or {}).get("content") or []]
        k = text.find("<asr_text>"); hyp = text[k + 10:].strip() if k >= 0 else text.strip()
        a, b, cc, d = score(ref, hyp)
        fo.write(json.dumps({"i": i, "file": f, "ref": ref, "hyp": hyp, "lang": text[:k] if k >= 0 else "", "wer": round(a / max(b, 1), 4),
                             "cer": round(cc / max(d, 1), 4), "words": b, "sec": round(time.time() - t, 2), "toks": toks}, ensure_ascii=False) + "\n")
        fo.flush()
        print(i, round(a / max(b, 1), 3), flush=True)
print("RUN DONE", out)
