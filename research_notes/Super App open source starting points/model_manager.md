# Models screen (hardware detection, model fit, HF download, checksum, licences): open-source starting points (as of 3 Dec 2026)

Scope: open-source code to reuse for an in-app "Models" screen in a Windows Tauri (Rust + web UI) local-AI app built on llama.cpp. The screen needs to detect hardware (RAM, GPU memory, AMD VGM, iGPU), recommend GGUF models that fit, download from Hugging Face with resume, verify SHA256, check disk space, show licences, and delete models.

Method: licences were read straight from each repo's LICENSE file on raw.githubusercontent.com (3 Dec 2026). Versions and dates came from the crates.io, PyPI and npm registry APIs. Docs came from huggingface.co. api.github.com was blocked, so there are no star counts. "Activity" means the date of the latest registry release.

## Comparison table (summary)

| Project | Repo | What it does | Licence | Activity (latest release) | Windows | What to reuse |
|---|---|---|---|---|---|---|
| hf-hub (Rust crate) | huggingface/hf-hub | Official Rust Hub client: model info, file list, download, Xet transfers, async and blocking | Apache-2.0 | 1.0.0, 10 Jul 2026 | Yes (pure Rust) | **Primary download and metadata layer for the Tauri backend** |
| huggingface_hub (Python) | huggingface/huggingface_hub | Reference client: download, cache, dry-run sizes, Xet | Apache-2.0 | 2.5.0, 26 Nov 2026 | Yes | Reference behaviour (cache layout, dry-run, local_dir metadata). Use it in-app only if a Python sidecar exists |
| hf_xet / xet-core | huggingface/xet-core | Chunk-dedup Xet transfer engine (Rust) | Apache-2.0 | hf_xet 1.8.0, 30 Oct 2026 | Yes | Comes in through hf-hub's Xet support |
| hf_transfer | huggingface/hf_transfer | Old fast LFS downloader | Apache-2.0 | 0.1.9, Jan 2025 | Yes | **Do not use: deprecated**, use hf_xet instead |
| @huggingface/hub (JS) | huggingface/huggingface.js | JS Hub client (list files, model info) | MIT | 2.18.1, 1 Dec 2026 | Yes (runs in the webview) | Optional: reading model info from the UI side |
| @huggingface/gguf (JS) | huggingface/huggingface.js | Reads GGUF metadata and tensor info from a **remote URL** without downloading the whole file | MIT | 0.4.6, 4 Aug 2026 | Yes | Show architecture, quant, context and parameter count before download |
| gguf-py (`gguf` on PyPI) | ggml-org/llama.cpp | Reference GGUF reader and writer | MIT (llama.cpp) | 0.19.0, 6 May 2026 | Yes | Reference only |
| gguf-parser-go | gpustack/gguf-parser-go | Parses remote GGUF in chunks; **estimates RAM/VRAM** per offload, context size, flash-attn and multi-GPU | MIT | Active (copyright 2024-2026; release date not verified) | Yes (prebuilt binaries) | Bundle as a sidecar, or port its memory-estimate formulas to Rust |
| Rust GGUF crates | gguf-rs-lib (ThreatFlux/gguf), ggus (InfiniTensor/gguf) | Read GGUF headers locally | Not verified | gguf-rs-lib 0.3.9 (Nov 2026); ggus 0.5.1 (Jun 2025) | Likely | Optional native header reader. **Check the licence before use** |
| llmfit | AlexsJones/llmfit | Detects hardware, scores models by fit, speed and quality, MoE-aware, TUI + REST API | MIT | 1.1.22, 2 Dec 2026 (very active) | Yes, but **Windows GPU detection is NVIDIA-only** | Scoring and fit logic plus its model database idea. AMD on Windows must be added |
| llama.cpp `--fit` | ggml-org/llama.cpp | Server sets context and offload automatically to fit device memory | MIT | Very active | Yes | **Final source of truth at load time**. Use `--fit on` with `--fit-target` and `--fit-ctx` |
| Jan tauri-plugin-hardware | janhq/jan (src-tauri/plugins/tauri-plugin-hardware) | Tauri v2 plugin: CPU and RAM (sysinfo), GPUs via Vulkan heaps (vulkano/ash), NVIDIA via NVML, AMD on Windows via ADL DLL | Apache-2.0 (asks for attribution in user-facing docs) | v0.8.3 plugin, Jan active | Yes | **Closest drop-in for our Tauri hardware detection** |
| sysinfo (crate) | GuillaumeGomez/sysinfo | RAM, CPU and disk total/free (disk-space check) | MIT | 0.40.5, 30 Nov 2026 | Yes | RAM and **free disk space** before download |
| nvml-wrapper / ash / windows crates | | NVIDIA NVML; Vulkan bindings; Win32 bindings (DXGI) | MIT OR Apache-2.0 | 0.13.0 (Aug 2026) / 0.38.0 (Apr 2024) / 0.101.0 (Nov 2026) | Yes | GPU memory queries |
| AMD ADLX SDK | GPUOpen-LibrariesAndSDKs/ADLX | AMD GPU control and monitoring SDK | **Proprietary AMD SDK licence, NOT MIT/Apache/BSD: flag** | Active | Windows | Avoid, or keep optional. Use only the documented driver DLL at runtime |
| Ollama | ollama/ollama | GPU discovery (ROCm + Vulkan) | MIT | Active | Yes | Reference for GPU discovery logic and supported-AMD-GPU lists |
| LM Studio / Msty | n/a | Closed source | n/a | n/a | n/a | UX reference only |

## Hugging Face download libraries (resume, Xet, checksum, disk space)

### Takeaway
For a Tauri app, the official Rust crate `hf-hub` 1.0 (Apache-2.0, now Xet-capable and a mirror of the Python API) is the natural download layer. The HF API gives per-file `size` and `lfs.sha256`, which is enough for a disk-space check before download and SHA256 verification after it. `hf_transfer` is deprecated in favour of `hf_xet`.

### Cited Findings
- `hf-hub` describes itself as the Rust client for the Hub and "the Rust equivalent of the Python `huggingface_hub` library". It has async `HFClient` and blocking `HFClientSync` (feature `blocking`), file download, repo tree listing, and "Xet high-performance transfers". The current version is 1.0.0. — [hf-hub README](https://raw.githubusercontent.com/huggingface/hf-hub/HEAD/README.md)
- hf-hub 1.0.0 was published 10 Jul 2026 and has about 26.9M downloads. Its licence is Apache-2.0. — [crates.io hf-hub](https://crates.io/crates/hf-hub); [LICENSE](https://raw.githubusercontent.com/huggingface/hf-hub/HEAD/LICENSE)
- huggingface_hub (Python) 2.5.0 was released 26 Nov 2026 under Apache-2.0. hf_xet 1.8.0 was released 30 Oct 2026 under Apache-2.0. — [PyPI huggingface_hub](https://pypi.org/project/huggingface_hub/); [PyPI hf_xet](https://pypi.org/project/hf_xet/)
- Quote from the docs: "`hf_transfer` was formerly used with the LFS storage backend and is now deprecated; use `hf_xet` instead." `hf_xet` is installed automatically from huggingface_hub 0.32.0 onward. When hf_xet downloads, it queries Xet CAS "with the LFS SHA256 hash for this file" and downloads only the needed xorb ranges. — [HF download guide](https://huggingface.co/docs/huggingface_hub/guides/download)
- Dry-run mode (`dry_run=True` / `--dry-run`) returns, for each file, its size, whether it is cached and whether it would be downloaded. This is a good model for a "this needs X GB" prompt. — [HF download guide](https://huggingface.co/docs/huggingface_hub/guides/download)
- `local_dir` downloads keep a `.cache/huggingface/` metadata folder so that files are not downloaded again when they are already up to date. — [HF download guide](https://huggingface.co/docs/huggingface_hub/guides/download)
- The model API (`/api/models/{repo}?blobs=true&expand[]=siblings...`) returns each file's `rfilename` and `size`. LFS-stored files (every GGUF) also carry `lfs.sha256` and `lfs.size`. Example: `Llama-3.2-3B-Instruct-IQ3_M.gguf` has size 1599668768 and sha256 `deac83b5…b228`. — [HF API response for bartowski/Llama-3.2-3B-Instruct-GGUF](https://huggingface.co/api/models/bartowski/Llama-3.2-3B-Instruct-GGUF?blobs=true&expand[]=cardData&expand[]=gguf&expand[]=siblings)
- `@huggingface/hub` (JS) 2.18.1 was released 1 Dec 2026 under MIT. — [npm](https://www.npmjs.com/package/@huggingface/hub)
- `sysinfo` 0.40.5 (MIT, 30 Nov 2026) covers RAM and disks and can be used for the free-space check. Jan's hardware plugin already depends on it. — [crates.io sysinfo](https://crates.io/crates/sysinfo); [Jan plugin Cargo.toml](https://raw.githubusercontent.com/janhq/jan/HEAD/src-tauri/plugins/tauri-plugin-hardware/Cargo.toml)

### Inferences
- Checksum flow: take `lfs.sha256` from the API → stream the file into a `.part` file → hash it with the `sha2` crate while it downloads (or afterwards) → compare → atomic rename. This is exact work for code, as the CLAUDE.md rule asks. Hashing while downloading avoids reading 20+ GB a second time.
- Disk-space check: the sum of `siblings[].size` for the chosen files, plus a margin, must be below the free space that sysinfo reports for the target drive. Run it before the download starts and again before the final rename.
- If hf-hub's resume behaviour (see Gaps) is not enough, a plain HTTP `Range: bytes=N-` GET on `https://huggingface.co/{repo}/resolve/{rev}/{file}` (via reqwest) gives simple, controllable resume for single GGUF files. This only applies to the HTTP/LFS path, not Xet.

### Gaps
- Not verified from a primary source this session: whether hf-hub 1.0 resumes interrupted downloads, and whether it verifies SHA256 itself. Its README does not mention it. Training-era knowledge says huggingface_hub (Python) resumes from `.incomplete` files by default, but the fetched guide did not state it. Read the hf-hub source or docs.rs before relying on it.
- hf-hub's Windows-specific behaviour (symlinks in its cache on Windows) was not checked. Python huggingface_hub historically falls back to copies when Windows has no symlink permission. Using `local_dir`-style flat storage avoids the issue.

## GGUF metadata readers (size, architecture, quant before download)

### Takeaway
Two MIT options read a remote GGUF header with HTTP range requests and do not download the whole file: `@huggingface/gguf` (JS, runs in the Tauri webview) and gguf-parser-go. The HF API also exposes a `gguf` summary object directly, which is the cheapest option.

### Cited Findings
- `@huggingface/gguf` is "a GGUF parser that works on remotely hosted files". It returns `metadata` (architecture, file_type, name, …) and `tensorInfos` (shape, dtype) from a URL, and can also read local files in Node. Licence MIT; version 0.4.6 (4 Aug 2026). — [README](https://raw.githubusercontent.com/huggingface/huggingface.js/HEAD/packages/gguf/README.md); [npm](https://www.npmjs.com/package/@huggingface/gguf); [LICENSE](https://raw.githubusercontent.com/huggingface/huggingface.js/HEAD/LICENSE)
- The HF model API with `expand[]=gguf` returns e.g. `{"total": 3212749888, "architecture": "llama", "context_length": 131072}`. — [HF API example](https://huggingface.co/api/models/bartowski/Llama-3.2-3B-Instruct-GGUF?blobs=true&expand[]=cardData&expand[]=gguf&expand[]=siblings)
- gguf-parser-go claims: "No File Required … uses chunking reading to parse the metadata of remote GGUF file", "evaluation results … usually deviate from the actual usage by about 100MiB". It supports `--hf-repo/--hf-file`, ModelScope and Ollama sources, and LoRA/mmproj detection. — [gguf-parser-go README](https://raw.githubusercontent.com/gpustack/gguf-parser-go/HEAD/README.md)
- gguf-py ships on PyPI as `gguf` 0.19.0 (6 May 2026) from the llama.cpp repo (MIT). — [PyPI gguf](https://pypi.org/project/gguf/); [llama.cpp LICENSE](https://raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/LICENSE)
- Rust crates: `gguf-rs-lib` 0.3.9 (14 Nov 2026, repo ThreatFlux/gguf) and `ggus` 0.5.1 (5 Jun 2025, InfiniTensor/gguf). — [crates.io gguf-rs-lib](https://crates.io/crates/gguf-rs-lib); [crates.io ggus](https://crates.io/crates/ggus)

### Inferences
- Simplest path: use the HF API's `gguf` object for the list view, and `@huggingface/gguf` in the webview for a details panel (quant type per tensor, layer count, head counts for KV-cache maths).

### Gaps
- The licences of gguf-rs-lib and ggus were not read. Check them before use.

## Model-fit calculators and hardware detection (llmfit, gguf-parser-go, llama.cpp --fit, Jan/Ollama/LM Studio)

### Takeaway
Use a two-layer approach. First, a quick code-based estimate to rank models (llmfit's scoring and gguf-parser-go's memory formulas, both MIT). Then let llama.cpp's built-in `--fit` (on by default) make the final context and offload decision at load time. Jan's Apache-2.0 Tauri hardware plugin is the most reusable detection code for a Tauri app. llmfit's Windows GPU detection is NVIDIA-only, so AMD on Windows (Ali's laptop) needs extra work.

### Cited Findings
- llmfit (MIT, v1.1.22 published 2 Dec 2026) "inspects your CPU, system RAM, GPU(s), VRAM, and accelerator configuration to recommend models across popular quantizations". It scores models on quality, speed, fit and context, and handles MoE and dynamic quant selection. It has a REST API (`/api/v1/system`, `/api/v1/models`) and is installable on Windows via `winget install AlexsJones.llmfit`. — [llmfit README](https://raw.githubusercontent.com/AlexsJones/llmfit/HEAD/README.md); [crates.io llmfit](https://crates.io/crates/llmfit); [LICENSE](https://raw.githubusercontent.com/AlexsJones/llmfit/HEAD/LICENSE)
- llmfit platform support: "Windows -- RAM and CPU detection works. NVIDIA GPU detection via `nvidia-smi` if installed." AMD detection uses `rocm-smi` ("VRAM may be unknown"), which is Linux-only in practice. — [llmfit platform-support.md](https://raw.githubusercontent.com/AlexsJones/llmfit/HEAD/docs/platform-support.md)
- llmfit points to llm-checker (Node.js, Ollama-based) as an alternative. It runs models for real but treats MoE models as dense. — [llmfit README](https://raw.githubusercontent.com/AlexsJones/llmfit/HEAD/README.md)
- llama.cpp server: `-fit, --fit [on|off]` "adjust unset arguments to fit in device memory … default: 'on'"; `--fit-target MiB0,…` sets the per-device margin (default 1024 MiB); `--fit-ctx N` sets the minimum context (default 4096); `--fit-print` also exists. The router mode measures a `min`/`max` memory for each model and unloads idle models (LRU) to make room. It "assumes host (CPU) memory is unlimited". — [llama.cpp server README](https://raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/tools/server/README.md); [common/arg.cpp](https://raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/common/arg.cpp)
- gguf-parser-go estimates RAM and VRAM for full, zero or specific layer offload, context size, flash attention, no-mmap, multi-GPU tensor split and RPC. It reports `UMA` (unified memory) and `NONUMA` columns. It cannot resolve llama.cpp's hardware-dependent `-1` (auto) layers. — [gguf-parser-go README](https://raw.githubusercontent.com/gpustack/gguf-parser-go/HEAD/README.md); [LICENSE MIT](https://raw.githubusercontent.com/gpustack/gguf-parser-go/HEAD/LICENSE)
- Jan's `tauri-plugin-hardware` (Apache-2.0, v0.8.3) uses `sysinfo`, `vulkano` and `ash` (Vulkan), `nvml-wrapper` (NVIDIA) and, on Windows, `libloading`. It computes GPU total memory by summing Vulkan memory heaps with the `DEVICE_LOCAL` flag. On Windows it reads AMD VRAM usage by loading `atiadlxx.dll`/`atiadlxy.dll` (the legacy AMD ADL driver library) at runtime. — [Cargo.toml](https://raw.githubusercontent.com/janhq/jan/HEAD/src-tauri/plugins/tauri-plugin-hardware/Cargo.toml); [vulkan.rs](https://raw.githubusercontent.com/janhq/jan/HEAD/src-tauri/plugins/tauri-plugin-hardware/src/vendor/vulkan.rs); [amd.rs](https://raw.githubusercontent.com/janhq/jan/HEAD/src-tauri/plugins/tauri-plugin-hardware/src/vendor/amd.rs)
- Jan's LICENSE is Apache-2.0 and adds: "Attribution is requested in user-facing documentation and materials, where appropriate." — [Jan LICENSE](https://raw.githubusercontent.com/janhq/jan/HEAD/LICENSE)
- Ollama (MIT) supports AMD through ROCm (Windows needs a ROCm v7/HIP7-capable driver). Its supported list includes Ryzen AI Max+ 395/390/385 and Ryzen AI 9 HX 375/370 on Linux, and "Additional AMD GPU support is provided by the Vulkan Library". — [Ollama gpu.mdx](https://raw.githubusercontent.com/ollama/ollama/HEAD/docs/gpu.mdx); [LICENSE](https://raw.githubusercontent.com/ollama/ollama/HEAD/LICENSE)

### Inferences
- Recommended design: (1) Rust hardware probe adapted from Jan's plugin; (2) a "fits / tight / won't fit" badge computed in code: weights = GGUF file size, plus KV cache from the GGUF metadata (layers × heads × head_dim × ctx × bytes), plus a margin, compared against the usable GPU memory and RAM; (3) launch llama-server with `--fit on` so llama.cpp makes the final choice. Test the badge maths with a generator of hard cases (MoE, huge context, multi-file splits, mmproj), as the project rules ask.
- llmfit itself could run as a sidecar via its REST API. It would still miss AMD GPUs on Windows, so the in-house probe is needed either way.

### Gaps
- LM Studio and Msty are closed source, so how they detect hardware cannot be checked from code.

## Detecting AMD VGM / dedicated GPU memory on Windows (DXGI, Vulkan heaps, ADLX)

### Takeaway
No ready-made, permissively licensed library reliably reports AMD "Variable Graphics Memory" on Windows. The most practical approach is Vulkan `DEVICE_LOCAL` heap sizes (Jan's method, MIT/Apache crates), checked against DXGI adapter memory (Win32 via the `windows` crate) and total RAM. ADLX is under a proprietary AMD licence, so it is flagged.

### Cited Findings
- The ADLX SDK is licensed under an AMD "SOFTWARE DEVELOPMENT KIT LICENSE AGREEMENT" (PDF in the repo). It is a "revocable, non-transferable" licence, the licensed purpose is "software for use solely with the appropriate AMD hardware products", and distribution is allowed "solely in Object Code form" under an end-user licence that meets AMD's Section 3 conditions. It is **not** MIT, Apache or BSD. — [ADLX SDK License Agreement PDF](https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/ADLX/main/ADLX%20SDK%20License%20Agreement.pdf); [ADLX README](https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/ADLX/main/README.md)
- AMD says Variable Graphics Memory (a newer driver) lets Ryzen AI Max+ run models up to 128B parameters in Vulkan llama.cpp/LM Studio on Windows. A Japanese report says the VGM maximum is 75% of system memory (96 GB on a 128 GB machine). — [AMD blog](https://www.amd.com/en/blogs/2025/amd-ryzen-ai-max-upgraded-run-up-to-128-billion-parameter-llms-lm-studio.html); [PC Watch](https://pc.watch.impress.co.jp/docs/news/2035339.html) (fetched only through search snippets)
- AMD ROCm docs: Strix Halo memory is mapped, not physically partitioned. — [ROCm Strix Halo optimization](https://rocm.docs.amd.com/en/docs-7.2.0/how-to/system-optimization/strixhalo.html) (search snippet)
- llama.cpp had a Vulkan UMA memory detection bug (it saw only 32 GB), fixed by PR #17110. Users have since reported allocation failures on newer builds, so detection has varied between versions. — [llama.cpp issue #18946](https://github.com/ggml-org/llama.cpp/issues/18946) (search snippet); single-user anecdote of a 3.5 GB cap on Windows: [DEV Community](https://dev.to/lanternproton/windows-vs-linux-for-local-ai-my-radeon-890m-has-96gb-of-ram-but-windows-only-lets-me-use-35gb-39ln) (low reliability)
- Rust crates available: `windows` 0.101.0 (MIT OR Apache-2.0, 30 Nov 2026), `ash` 0.38.0 (MIT OR Apache-2.0), `wgpu` 30.0.2 (MIT OR Apache-2.0), `nvml-wrapper` 0.13.0 (MIT OR Apache-2.0). — [crates.io windows](https://crates.io/crates/windows); [ash](https://crates.io/crates/ash); [wgpu](https://crates.io/crates/wgpu); [nvml-wrapper](https://crates.io/crates/nvml-wrapper)

### Inferences
- From training-era knowledge, not verified this session: DXGI `DXGI_ADAPTER_DESC1.DedicatedVideoMemory` / `SharedSystemMemory`, and `IDXGIAdapter3::QueryVideoMemoryInfo` (local/non-local budget), are the standard Windows APIs. Vulkan `VK_EXT_memory_budget` gives per-heap budget and usage. On an iGPU with VGM, the "dedicated" figure should roughly match the VGM setting chosen in Adrenalin/BIOS. Confirm this on Ali's real PX13 by printing DXGI, Vulkan heaps and Task Manager values side by side.
- Usable model memory on UMA should be treated as min(VGM dedicated + allowed shared, RAM − OS headroom). The UI should say "estimate" and let the user override, as llmfit's `--memory` flag does.
- Jan's runtime loading of the AMD driver's ADL DLL avoids shipping ADLX code. Whether that is covered by the ADL/ADLX licence is a legal question to check before copying.

### Gaps
- No primary source was found on how DXGI reports `DedicatedVideoMemory` when VGM is set on Strix Point/Halo. The AMD VGM FAQ page returned HTTP 503. Test on the real hardware.
- The legacy ADL SDK licence (as opposed to ADLX) was not checked.

## Licence display (reading licence fields from the HF API)

### Takeaway
Read `cardData.license` from the model API. If it is `other`, also show `license_name` and `license_link`. GGUF re-uploads (e.g. bartowski) usually copy the base model's licence (e.g. `llama3.2`). Show the base model's licence too, via the `base_model` metadata.

### Cited Findings
- Model card YAML has `license: "any valid license identifier"`. For custom licences use `license: other` plus `license_name` and `license_link` (example: `coqui-public-model-license`, `https://coqui.ai/cpml`). The licence can also link to a LICENSE file in the repo. — [HF model cards docs](https://huggingface.co/docs/hub/model-cards)
- `base_model` (with `base_model_relation: quantized`) links quantized repos to their base model. — [HF model cards docs](https://huggingface.co/docs/hub/model-cards)
- A live API response for bartowski/Llama-3.2-3B-Instruct-GGUF returned `cardData.license = "llama3.2"`. The fetch summary showed no `license:` tag in `tags`, so do not rely on tags alone. — [HF API](https://huggingface.co/api/models/bartowski/Llama-3.2-3B-Instruct-GGUF?blobs=true&expand[]=cardData&expand[]=gguf&expand[]=siblings)

### Inferences
- The app should map common IDs (apache-2.0, mit, llama3.x, gemma, qwen, other) to a plain-language "commercial use OK? / restrictions" note in English and Arabic. That mapping is a fixed table in code, and the model should not decide it. Always link to the full text.
- Gated models (e.g. some Llama and Gemma originals) need an HF token and accepting terms. Prefer ungated GGUF mirrors, but still show the original licence.

### Gaps
- The exact API field for gated status (`gated`) and its values were not fetched this session.
