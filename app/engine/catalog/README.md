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
