"""Task 15: run FLEURS clips through the app's router and record the speech engine's memory every 25 clips.

The router is started the way host.rs starts it (router mode, --models-max 0, --no-models-autoload,
--models-preset <the preset speech_memory.rs wrote>), the model is loaded with POST /models/load like
router.rs does, and each clip is asked the way transcribe.py ask_chat() does (chat endpoint, logprobs).
Every clip's text and token scores are saved (resumable), so 'before' and 'after' can be compared word for word.

usage: python3 -I speech_memory_run.py LLAMA_SERVER MODELS_DIR PRESET TSV AUDIO_DIR N SEED OUT.jsonl MEM.jsonl
       python3 -I speech_memory_run.py compare BEFORE.jsonl AFTER.jsonl MEM_BEFORE.jsonl MEM_AFTER.jsonl
"""
import base64, json, os, random, socket, subprocess, sys, time, urllib.request

if sys.argv[1] == "compare":  # same transcripts both ways? and the memory table, before → after
    rd = lambda p: {c["i"]: c for c in map(json.loads, open(p, encoding="utf-8"))}
    b, a = rd(sys.argv[2]), rd(sys.argv[3])
    both = sorted(set(b) & set(a))
    same = sum(b[i]["text"] == a[i]["text"] for i in both)
    tok = sum([t[0] for t in b[i]["toks"]] == [t[0] for t in a[i]["toks"]] for i in both)
    print(f"clips in both runs: {len(both)} (before {len(b)}, after {len(a)})")
    print(f"same text: {same}/{len(both)}; same tokens: {tok}/{len(both)}")
    for i in both:
        if b[i]["text"] != a[i]["text"]:
            print(f"  differs at clip {i}:\n    before: {b[i]['text'][:160]}\n    after:  {a[i]['text'][:160]}")
    mb = {m["clips"]: m for m in map(json.loads, open(sys.argv[4]))}
    ma = {m["clips"]: m for m in map(json.loads, open(sys.argv[5]))}
    print("| clips | before: engine MB | after: engine MB |")
    print("|---|---|---|")
    for k in sorted(set(mb) | set(ma)):
        print(f"| {k} | {mb.get(k, {}).get('engine_rss_mb', '—')} | {ma.get(k, {}).get('engine_rss_mb', '—')} |")
    print(f"peak (VmHWM, router + engine): before {max(m['peak_mb'] for m in mb.values())} MB, after {max(m['peak_mb'] for m in ma.values())} MB")
    sb = sum(c["sec"] for c in b.values()) / len(b); sa = sum(c["sec"] for c in a.values()) / len(a)
    print(f"seconds per clip: before {sb:.2f}, after {sa:.2f}")
    sys.exit(0)

server, models, preset, tsv, audio, n, seed, out, mem_out = sys.argv[1:10]
n, seed = int(n), int(seed)


def load_rows(path):  # the same reading as asr_eval.load(): (file, correct text), each file once
    rows, seen = [], set()
    for line in open(path, encoding="utf-8"):
        p = line.rstrip("\n").split("\t")
        if len(p) > 2 and p[1] not in seen:
            seen.add(p[1]); rows.append((p[1], p[2]))
    return rows


def free_port():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p


def call(port, method, path, body=None, timeout=900):
    req = urllib.request.Request(f"http://127.0.0.1:{port}{path}", method=method,
                                 data=json.dumps(body).encode() if body is not None else None,
                                 headers={"Content-Type": "application/json"})
    return json.loads(urllib.request.urlopen(req, timeout=timeout).read() or b"{}")


def tree(pid):
    """pid and all its children (the router starts one llama-server per loaded model)."""
    out, todo = [], [pid]
    while todo:
        p = todo.pop(); out.append(p)
        try:
            for t in os.listdir(f"/proc/{p}/task"):
                todo += [int(c) for c in open(f"/proc/{p}/task/{t}/children").read().split()]
        except OSError:
            pass
    return out


def status(pid, key):
    try:
        for l in open(f"/proc/{pid}/status"):
            if l.startswith(key + ":"):
                return int(l.split()[1]) // 1024  # MB
    except OSError:
        return 0
    return 0


def cmdline(pid):
    try:
        return open(f"/proc/{pid}/cmdline", "rb").read().replace(b"\0", b" ").decode()
    except OSError:
        return ""


rows = load_rows(tsv); random.Random(seed).shuffle(rows); rows = rows[:n]
done = set()
if os.path.exists(out):
    done = {json.loads(l)["i"] for l in open(out)}
port = free_port()
args = [server, "--host", "127.0.0.1", "--port", str(port), "--models-dir", models, "--models-max", "0",
        "--no-models-autoload", "--models-preset", preset]
router = subprocess.Popen(args, stdout=open(out + ".server.log", "a"), stderr=subprocess.STDOUT)
import signal
signal.signal(signal.SIGTERM, lambda *_: sys.exit("stopped"))  # stopped from outside: still stop the engine (finally)
try:
    for _ in range(120):
        try:
            call(port, "GET", "/models", timeout=5); break
        except Exception:
            time.sleep(1)
    t0 = time.time()
    call(port, "POST", "/models/load", {"model": "speech"})
    while True:  # wait like router.rs wait_for(): until the router says loaded
        st = [m for m in call(port, "GET", "/models")["data"] if m["id"] == "speech"][0]["status"]["value"]
        if st == "loaded": break
        if st not in ("loading", "unloaded"): raise SystemExit(f"speech: {st}")
        time.sleep(1)
    kids = [p for p in tree(router.pid) if p != router.pid]
    engine_cmd = " ".join(cmdline(p) for p in kids)
    print("loaded in", round(time.time() - t0, 1), "s; engine:", engine_cmd, flush=True)

    def record(k):
        ps = tree(router.pid)
        rec = {"clips": k, "rss_mb": sum(status(p, "VmRSS") for p in ps), "peak_mb": sum(status(p, "VmHWM") for p in ps),
               "engine_rss_mb": sum(status(p, "VmRSS") for p in ps if p != router.pid),
               "cache_ram_0": "--cache-ram 0" in engine_cmd, "preset": os.path.basename(preset), "t": round(time.time(), 1)}
        open(mem_out, "a").write(json.dumps(rec) + "\n")
        print("mem", rec, flush=True)

    record(len(done))
    with open(out, "a") as fo:
        for i, (f, ref) in enumerate(rows):
            if i in done: continue
            t = time.time()
            wav = open(os.path.join(audio, f), "rb").read()
            body = {"model": "speech", "logprobs": True, "max_tokens": 400, "temperature": 0,
                    "messages": [{"role": "user", "content": [{"type": "input_audio", "input_audio": {"data": base64.b64encode(wav).decode(), "format": "wav"}}]}]}
            try:
                c = call(port, "POST", "/v1/chat/completions", body)["choices"][0]
            except Exception as e:
                print("error", i, e, flush=True)
                if router.poll() is not None: raise SystemExit("router stopped")
                continue
            text = c["message"].get("content") or ""
            toks = [[x.get("token", ""), round(x.get("logprob", 0.0), 5)] for x in (c.get("logprobs") or {}).get("content") or []]
            fo.write(json.dumps({"i": i, "file": f, "ref": ref, "text": text, "sec": round(time.time() - t, 2), "toks": toks}, ensure_ascii=False) + "\n")
            fo.flush(); done.add(i)
            if len(done) % 25 == 0: record(len(done))
    print("RUN DONE", out, flush=True)
finally:
    router.terminate()
    try: router.wait(30)
    except Exception: router.kill()
