# Model list (catalog)

`team_p.json` is the app's list of models: for each model, its jobs, its licence and every file with
its exact size and SHA-256, pinned to one Hugging Face commit (so a file can never change under us).

**How it was made (2026-12-03):** from the Hugging Face API, `GET /api/models/<repo>` (licence, commit)
and `GET /api/models/<repo>/tree/main?recursive=1` (path, size, `lfs.oid` = SHA-256). The same numbers
are checked by the download code before a file is used.

**Folders on the laptop:** downloads go to `<app data>/downloads/<id>/`; only when every file is
checked does the folder move to `<app data>/models/<id>/`, where the engine (router mode) finds it.
Vision files start with `mmproj`, and models with several parts keep all parts in their folder
(llama.cpp b12966 rules, tools/server/README.md "models-dir").

## `cpu_bytes` (2026-12-10)
For a model with an engine rule that keeps tensors in normal memory (`"override-tensor": "…=CPU"`), `cpu_bytes`
is the exact size of those tensors. The memory planner counts `download − cpu_bytes` against the GPU memory
(`Model::gpu_mb`); the download size is still used for the disk. **Measure it, never guess:** `scripts/gguf_cpu_bytes.py` reads the GGUF part's
tensor table (header only, a 4 MB range request) and take the tensor's bytes (next tensor's offset − its offset, or
the end of the file). Measured 2026-12-10: brain `per_layer_token_embd.weight` = 28,800,138,240 (the whole of part 2);
qwen4 `per_layer_token_embd.weight` = 11,520,258,048 (inside part 2). Without the rule, a `cpu_bytes` is refused.
