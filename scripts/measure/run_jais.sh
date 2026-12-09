#!/bin/bash
# keeps the Jais server up (one slot) and resumes the clip-by-clip run until all 428 clips are done
J=${JAIS_DIR:?set JAIS_DIR to the folder with fork/, hf/ and fleurs/}; cd $J
for round in $(seq 1 8); do
  pgrep -f "llama-server -m hf/Jais" >/dev/null || { fork/build/bin/llama-server -m hf/Jais-ASR-Q8_0.gguf --mmproj hf/mmproj-Jais-ASR-F16.gguf --host 127.0.0.1 --port 8091 -np 1 -c 4096 -t $(nproc) > server.log 2>&1 & }
  for i in $(seq 1 60); do curl -sf http://127.0.0.1:8091/health >/dev/null && break; sleep 5; done
  python3 -I "$(dirname "$0")/resume_eval.py" http://127.0.0.1:8091 fleurs/test.tsv fleurs/test/test 428 clips.jsonl 2>>resume.err && break
  echo "round $round stopped at $(wc -l < clips.jsonl) clips" >> resume.err
done
echo "clips done: $(wc -l < clips.jsonl)"
