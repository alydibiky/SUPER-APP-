# Local image generation & editing for interior-design renders on ASUS ProArt PX13 (Ryzen AI Max+ 395 / Strix Halo, gfx1151, 128 GB) — Windows 11, as of Dec 2026

> Method note: researched 2026-12-02. In this session, direct page fetches were blocked by the network allow-list (kyuz0.github.io, rocm.blogs.amd.com, www.amd.com, www.asus.com could not be opened). Everything below comes from web-search result snippets of the cited pages, not full-page reads. Treat numbers as "reported", and re-check the live pages before shipping anything. Licence facts flagged "(not re-verified)" come from prior knowledge and must be checked on the model card.

## 1. How to run it on Windows: ComfyUI + ROCm on Strix Halo in late 2026 (installers, versions, known issues)

### Takeaway
ComfyUI has had official AMD ROCm support on Windows since ComfyUI Desktop v0.7.0 (January 2026). Ryzen AI Max+ (gfx1151) is a first-class, tested target. The easiest route is the ComfyUI Desktop installer with the ROCm backend, or the AMD Adrenalin "AI Bundle", which includes ComfyUI, Amuse, Ollama and LM Studio. Newer ROCm builds (7.2.x, and 7.13/7.14 nightlies) run natively on Windows with no WSL. Expect AMD-specific workarounds: VAE memory/tiling, `--force-fp32` for black images, `--disable-dynamic-vram`.

### Cited Findings
- ComfyUI announced official AMD ROCm support starting with Windows ComfyUI Desktop v0.7.0. It works in the Desktop, Portable and Git installs and is built on ROCm 7.1.1. The installer lets you choose the ROCm backend. — [ComfyUI blog](https://blog.comfy.org/p/official-amd-rocm-support-arrives); [ComfyUI on X](https://x.com/ComfyUI/status/2008384996571320642)
- AMD's installer supports Ryzen AI Max+. AMD recommends 128 GB RAM with 64 GB allocated to graphics memory. AMD called the first release "early / beta-like". — [AdwaitX](https://www.adwaitx.com/amd-comfyui-rocm-7-1-1-windows-installer/); [GIGAZINE](https://gigazine.net/gsc_news/en/20260107-amd-comfyui-rocm/)
- AMD's ROCm blog "Local Image and Video Generation on AMD Ryzen AI Max+ Processor (Windows)" says ROCm 7.2.1 runs PyTorch, and so ComfyUI, natively on Windows on a Ryzen AI Max+ 395 with no WSL. — [AMD ROCm Blogs](https://rocm.blogs.amd.com/artificial-intelligence/comfyui-windows/README.html)
- AMD's ROCm 7.9.0 preview docs say ComfyUI on Windows is tested only on gfx1151 Ryzen AI APUs. They install PyTorch 2.9.0 from AMD's gfx1151 wheel index. — [ROCm docs 7.9.0 preview](https://rocm.docs.amd.com/en/7.9.0-preview/install/pytorch-comfyui.html)
- Community guides report ComfyUI working on ROCm 7.14 on Strix Halo, using AMD's multi-arch index with the `device-gfx1151` extra. They also say ComfyUI's AMD docs recommend ROCm 7.2. — [Uncompiled.Tools](https://uncompiled.tools/posts/using-comfyui-with-rocm-714/)
- A one-shot Windows bootstrap script sets up ComfyUI Portable with ROCm 7.13 gfx1151 wheels and adds an idle-exit supervisor. — [nizhouding-tech/strix-halo-comfyui-bootstrap](https://github.com/nizhouding-tech/strix-halo-comfyui-bootstrap)
- The AMD Adrenalin Edition "AI Bundle" first shipped in Adrenalin 26.1.1 as an optional install. It contains PyTorch on Windows, ComfyUI (ROCm), Ollama, LM Studio and Amuse. It needs about 35 GB of disk. Supported hardware is Radeon RX 7700 or better, or Ryzen AI 300-series APUs or newer. — [AMD AI Bundle FAQ](https://www.amd.com/en/resources/support-articles/faqs/ai_bundle.html); [Guru3D](https://www.guru3d.com/story/amd-adrenalin-2611-adds-optional-ai-bundle-and-fresh-game-fixes/); [AMD blog](https://amd.com/en/blogs/2026/amd-software-adrenalin-edition-ai-bundle-ai-made-si.html)
- Coverage says ComfyUI on ROCm is "less smooth than CUDA". Custom nodes that assume NVIDIA cause friction. — [AI Foundation Tools](https://aifoundationtools.com/comfyui-2026-updates/)
- **Known issues (from GitHub issue reports):**
  - Windows 11, gfx1151: a tiled video-VAE decode (LTX-2.3 22B) crashes in MIOpen Conv3d at tile 512 but works at tile 256. It reproduces on ROCm 7.2 and on a 7.13 nightly. It is not an out-of-memory error. — [ROCm/TheRock #5845](https://github.com/ROCm/TheRock/issues/5845)
  - gfx1151: with Dynamic VRAM enabled, a run gets "CUDA error: out of memory" at the first sampling step. The workaround is `--disable-dynamic-vram`. — [ComfyUI #17063](https://github.com/Comfy-Org/ComfyUI/issues/17063)
  - gfx1151: bf16 sampling gives NaN values and black images. The workaround is `--force-fp32`. — [LocalAIMaster guide](https://localaimaster.com/blog/comfyui-amd-rocm-image-generation) (cites ComfyUI #14249)
  - On ROCm 7.0/7.2, VAE decode uses too much memory, falls back to tiled decode and becomes slow. Performance stays degraded after that fallback. — [TheRock #9157](https://github.com/ROCm/TheRock/issues/9157); [TheRock #4735](https://github.com/ROCm/TheRock/issues/4735); [ComfyUI #12744](https://github.com/Comfy-Org/ComfyUI/issues/12744)
  - A ComfyUI PR fixes "Windows shared memory spilling" with adaptive model loading. This matters on unified-memory APUs. — [ComfyUI PR #11845](https://github.com/Comfy-Org/ComfyUI/pull/11845)
- **Alternative engine:** Lemonade SDK 11.6 added "TheNoise", an experimental ROCm diffusion engine for image generation and editing on Strix Halo and Strix Point iGPUs. Its authors say it performs about the same as ComfyUI and sometimes better (their own claim). — [Phoronix](https://www.phoronix.com/news/Lemonade-SDK-11.6); [lemonade-sdk/thenoise](https://github.com/lemonade-sdk/thenoise)
- **Linux-only:** kyuz0's `amd-strix-halo-comfyui-toolboxes` are Fedora toolbox containers. Their benchmark page is kyuz0.github.io/amd-strix-halo-comfyui-toolboxes, and you run it with `python /opt/benchmark_workflows.py`. I could not open the page to read the numbers. — [kyuz0 repo](https://github.com/kyuz0/amd-strix-halo-comfyui-toolboxes); [Framework forum](https://community.frame.work/t/new-comfyui-toolbox-for-image-video-generation/80723)

### Inferences
- **Recommendation for the Super App:** use **ComfyUI Portable (or Git install) with AMD's gfx1151 ROCm 7.2.x PyTorch wheels**, run as a headless background server and driven through ComfyUI's HTTP/WebSocket API. Desktop is a GUI app, which makes it harder to run as a quiet background service. Use the AI-Bundle / Desktop install only to check quickly that the hardware works. Pin exact ROCm and PyTorch versions, because issue reports show regressions between 6.4 → 7.0 → 7.2.
- Launch flags worth testing on day one: `--disable-dynamic-vram`, plus `--force-fp32` (or fp16) if images come out black. Keep video-VAE tile size at 256.
- Set the BIOS/Adrenalin graphics-memory split to about 64–96 GB so large models (Qwen-Image 20B in BF16 is about 40 GB) fit without spilling.
- TheNoise (Lemonade) is a plausible lighter engine. Lemonade may already serve the LLM side, so one server could handle both, but it is "experimental".

### Gaps
- I could not confirm which ROCm version the ComfyUI Desktop/Portable builds ship by default in Dec 2026. Sources disagree on 7.1.1 vs 7.2.x.
- I could not read kyuz0's ComfyUI benchmark table (fetch blocked). Those numbers are Linux-only anyway.
- I found no Windows-specific measured ComfyUI numbers from AMD's blog (fetch blocked).

## 2. Models and measured speed on Strix Halo: (a) text-to-image, (b) editing, (c) video / 3D, with licences

### Takeaway
The only like-for-like Strix Halo table found comes from Lemonade's TheNoise engine, not ComfyUI (gfx1151, 128 GB, seconds per image at 1024×1024 after warm-up). It reports Qwen-Image-2512 at 9.7 s (4-step), FLUX.2 klein 9B at 9.6 s, Z-Image Turbo at 14.3 s and Qwen-Image-Edit-2511 at 21.7 s (4-step). Native ComfyUI reports on Strix Halo are slower and loosely controlled: about 20 s for Z-Image Turbo and about 264 s for a 20-step Qwen-Image-Edit. On licences, the safe-to-ship models are Apache-2.0: Z-Image Turbo, FLUX.2 klein **4B** and the Qwen-Image 2512 / Edit-2511 line. FLUX.2 klein 9B is non-commercial. Qwen-Image 2.1 (7.1B) is "research / non-commercial". FLUX 3 Image Klein and LTX-2 are free only below a revenue threshold.

### Cited Findings
**Speed: TheNoise engine on Strix Halo (gfx1151, 128 GB), seconds per image, 1024² / 1536×2048. The README says the OS is unspecified; it is a Lemonade backend, Linux and Windows.** — [lemonade-sdk/thenoise README](https://github.com/lemonade-sdk/thenoise/blob/main/README.md)
| Model (precision, steps) | 1024×1024 | 1536×2048 |
|---|---|---|
| Qwen-Image 2512 (BF16, 4 steps) | 9.7 s | 34.9 s |
| FLUX.2 klein 9B (INT8-ConvRot, 4 steps) | 9.6 s | 34.3 s |
| Z-Image Turbo (8 steps) | 14.3 s | 53.8 s |
| Qwen-Image 2.1 Turbo (INT8, 8 steps) | 17.8 s | 65 s |
| FLUX 3 Klein (INT8, 15 steps) | 13.4 s | 75.8 s |
| Krea 2 Turbo (BF16 / INT8, 8 steps) | 33.8 / 26.7 s | 117.6 / 99 s |
| Qwen-Image-Edit 2511 (BF16, 4 steps), **edit** | 21.7 s | 14.2 s (snippet value looks odd; verify) |
| Fibo 2.0 Turbo Edit (INT8, 4 steps), **edit** | 9.2 s | 35.6 s |
- Two snippet versions of this table differed slightly (e.g. MOSS-Image 48.3 vs 51.2 s). Check the live README. — [thenoise](https://github.com/lemonade-sdk/thenoise)

**Speed: ComfyUI on Strix Halo (community, mixed setups)**
- Z-Image-Turbo, 8 steps: about 20 s. Qwen-Image-Edit, 20 steps: about 264 s. OS/resolution not stated in snippet. — [missionslog.com Strix Halo ComfyUI guide](https://missionslog.com/en/comfyui-strix-halo-setup/)
- Z-Image at native 1920×1080: about 54 s. With a ×4 upscale: about 150 s. Linux. — [Medium, cdbb_writes](https://medium.com/@cdbb_writes/from-bare-metal-to-ai-powerhouse-setting-up-amds-strix-halo-a58a1f3bc675)

**Video speed on Strix Halo (Linux ROCm containers)**
- LTX-2: 768×512, 49 frames (about 2 s) takes about 6 min; 97 frames (about 4 s) takes about 12 min. Wan 2.2 Lightning T2V: 832×480, 73 frames (about 3 s) takes about 30 min. — [matthewhand/amd-strix-halo-image-video-distrobox](https://github.com/matthewhand/amd-strix-halo-image-video-distrobox)
- A Strix Halo user reports 10-second talking-head videos with native audio in about 10 min (LTX-2). — [Medium, bkpaine1](https://medium.com/@bkpaine1/i-use-amd-strix-halo-for-ai-video-inference-and-lora-daily-you-can-too-8b359b97e08c)

**Licences**
- **Z-Image Turbo** (6B, Tongyi-MAI) is Apache-2.0, and commercial use is allowed. **Z-Image-Edit** is still listed "To be released" on the official card. — [HF Tongyi-MAI/Z-Image-Turbo](https://huggingface.co/Tongyi-MAI/Z-Image-Turbo/blame/main/README.md); [arXiv 2511.22699](https://arxiv.org/html/2511.22699v2); [invideo](https://invideo.io/blog/z-image-ai-image-generator/)
- **FLUX.2 [klein] 4B** (distilled and Base) is Apache-2.0, and commercial use is allowed. **FLUX.2 [klein] 9B** uses the FLUX Non-Commercial License, so commercial use needs a separate agreement. — [BFL blog](https://bfl.ai/blog/flux2-klein-towards-interactive-visual-intelligence?lid=ECSSqRZRPUuf3RTN); [HF FLUX.2-klein-base-4B](https://huggingface.co/black-forest-labs/FLUX.2-klein-base-4B); [VentureBeat](https://venturebeat.com/technology/black-forest-labs-launches-open-source-flux-2-klein-to-generate-ai-images-in)
- **FLUX 3 Image Klein** (5.6B, released 15 Oct 2026, generates and edits, up to 10 reference images) is free for commercial use only for businesses under about USD 5M revenue. Larger companies need a paid self-host licence. — [VentureBeat](https://venturebeat.com/technology/black-forest-labs-opens-flux-3-image-klein-weights-with-free-commercial-use-limited-to-smaller-businesses); [BFL blog](https://bfl.ai/blog/flux-3-image-klein); [Magica](https://magica.com/news/black-forest-labs-flux-3-image-klein-open-weights)
- **Qwen-Image / Qwen-Image-Edit-2511** (released 23 Dec 2025) are Apache-2.0. — [HF Qwen/Qwen-Image-Edit-2511](https://huggingface.co/Qwen/Qwen-Image-Edit-2511); [invideo licence matrix](https://invideo.io/blog/open-source-image-models-licenses/)
- **Qwen-Image 2.0 / 2.0 Pro** are API-only, with no open weights. **Qwen-Image 2.1** (about 7.1B) has open weights under the **Qwen Research License**, which says "for non-commercial purposes only". This is the "7B open weights you cannot ship" claim, and it is confirmed. Earlier Apache-2.0 Qwen releases keep their licence. — [askaillex](https://askaillex.com/articles/radar-qwen-image-21-research-licence/); [invideo Qwen explainer](https://invideo.io/blog/qwen-image-ai-generator/); [freakyjolly](https://freakyjolly.com/qwen-image-edit-2509-vs-2511-vs-2512-vs-2-1/)
- **LTX-2 / LTX-2.3** use the LTX-2 Community License (5 Jan 2026). It is free, including commercial use, for organisations under USD 10M annual revenue (affiliates counted together). Above that you need a paid licence. — [ltx.io licence](https://ltx.io/model/license); [ScanCode LicenseDB](https://scancode-licensedb.aboutcode.org/ltx-2-cla-2026.html)

**Image-to-3D on Strix Halo**
- AMD's ROCm docs include a Hunyuan3D 2.1 ComfyUI template. — [ROCm ComfyUI docs](https://rocm.docs.amd.com/projects/comfyui/en/docs-26.04/how-to/hunyuan3d-workflow.html)
- On a Ryzen AI Max+ 395, Hunyuan3D shape generation worked but texture generation failed after several porting attempts. — [zenn.dev](https://zenn.dev/hawkymisc/articles/443c26893fd183)
- trellis.cpp v0.4.3 produced 7 image→3D reconstructions end to end on a single Radeon 8060S. — [trellis.cpp wiki](https://github.com/pwilkin/trellis.cpp/wiki)

### Inferences
- **(a) Text-to-image photoreal interiors, ranked for a commercial app:** (1) **Qwen-Image-2512**, about 20B, Apache-2.0, about 10 s/1024² at 4 steps with a lightning LoRA (TheNoise). (2) **Z-Image Turbo**, 6B, Apache-2.0, about 14–20 s, light on memory and strong photorealism. (3) **FLUX.2 klein 4B**, Apache-2.0. The 9B is faster per quality but non-commercial. FLUX 3 Image Klein is the best option if Ali's business stays under USD 5M.
- **(b) Editing a real room photo:** (1) **Qwen-Image-Edit-2511** (Apache-2.0, about 22 s at 4 steps, or about 4–5 min at 20 steps in ComfyUI). (2) **FLUX.2 klein 4B** reference-editing (Apache-2.0). (3) FLUX 3 Image Klein (revenue-limited licence).
- **(c) Video:** LTX-2/2.3 (minutes per few-second clip, free under USD 10M) is the practical choice. Wan 2.2 is far too slow on this iGPU. **3D:** TRELLIS via trellis.cpp is the only reported working end-to-end path on the 8060S, and it is experimental.
- Per CLAUDE.md, model choice is "fuzzy", but sizes, dimensions and cutting lists must come from code, never from the generated image.

### Gaps
- **Wan 2.2 licence** (believed Apache-2.0), **HiDream-I1** (believed MIT) and **SD3.5** (Stability Community License, free under USD 1M revenue): not re-verified in this session. Check the model cards.
- I found no Strix Halo speed numbers for HiDream, SD3.5 or Wan 2.5 (Wan 2.5 is believed API-only; not verified).
- I found no Windows-specific seconds-per-image figure for ComfyUI on Strix Halo with a fixed resolution and step count. Ali should run a local benchmark.
- No source gave image-to-3D timings on Strix Halo.

## 3. Which approach best preserves room layout and geometry (depth ControlNet, masked inpainting, instruction editing)?

### Takeaway
Explicit geometry conditioning works best for keeping walls, windows and perspective fixed: a depth or canny ControlNet, plus masks for local changes. Instruction editors like FLUX.2 and Qwen-Image-Edit look more realistic but can drift in geometry. The best pipeline combines both: a depth map from the photo with a ControlNet (or a geometry-tuned LoRA), and masked inpainting for single-object swaps.

### Cited Findings
- An arXiv paper on room defurnishing (2026) says prompt-based editors such as FLUX.2 and Qwen-Image-Edit are highly realistic but have "no explicit geometric constraints". In its benchmark, Layout Error was 1.84 for SD+LoRA+ControlNet, 2.03 for base FLUX.2 and 1.41 for a FLUX.2 LoRA fine-tune. ControlNet had worse texture fidelity (LPIPS). — [arXiv 2610.34597](https://arxiv.org/html/2610.34597)
- ComfyUI's "AI Interior Design" use-case page recommends depth/canny ControlNet, including the Qwen InstantX ControlNet workflow, for layout-preserving redesign. This is vendor guidance, not a benchmark. — [comfy.org AI Interior Design](https://comfy.org/workflows/use-cases/ai-interior-design/)
- An anecdotal vendor comparison found Flux 2 Max kept untouched regions more faithfully. Qwen was "about as good" for broad room restyling. — [renza.ai](https://renza.ai/compare/qwen-image-vs-flux-2)
- For changes you can mark with a rectangle, masked inpainting is faster and more exact than instruction editing. — [promptzone](https://www.promptzone.com/hyun_arellano/instruction-based-image-editing-with-flux-kontext-and-qwen-5bej)

### Inferences
- Suggested Super App pipeline: (1) estimate depth from Ali's room photo with a depth model, (2) run Qwen-Image (or Z-Image) with a depth ControlNet for full restyles, (3) use Qwen-Image-Edit-2511 with a mask for "replace this sofa", (4) have code check geometry afterwards (compare edge or depth maps before and after) and reject results that drifted. Real measurements must come from the user or from code, never from the generated render.

### Gaps
- I found no direct Qwen-Image-Edit vs FLUX.2 benchmark for room layout preservation.
- Availability and licence of depth ControlNets for Z-Image and FLUX.2 klein on ROCm were not verified.

## 4. Preinstalled ASUS MuseTree / "AI Image Agent_ROCm" on ProArt laptops: what is it, is it useful?

### Takeaway
MuseTree is ASUS's offline "AI image inspiration" app preinstalled on ProArt P16/PX13. Its features include an Idea Map, a Style Mixer and 5-second text- or image-to-video. One ASUS FAQ says it supports only **SD 1.5** `.safetensors` models. It is a creative toy and not useful for layout-accurate interior editing. It cannot serve as a back end for the Super App. I found no public source for the name "AI Image Agent_ROCm". It is most likely MuseTree's bundled ROCm runtime or component on the AMD ProArt, but this is unconfirmed.

### Cited Findings
- MuseTree is "an AI image inspiration generation application", generates offline on the device, and is preinstalled on ProArt P16/PX13. It is also available on PCs with ASUS GeForce RTX 40/50 cards. — [ASUS FAQ 1053396](https://www.asus.com/global/support/faq/1053396/); [ASUS ProArt MuseTree](https://www.asus.com/proart/software-solutions/musetree/)
- Features: Idea Map, Style Mixer, and a 5-second video from text or an image. Only SD 1.5 `.safetensors` models are supported. Not available in China. — [ROG/ASUS FAQ](https://rog.asus.com/support/faq/1053396/)
- ASUS marketing calls it a tool that "unifies multiple generative AI models to produce images, videos, 3D assets, and audio". — [ASUS Creator AI](https://www.asus.com/ai/creator-ai/)

### Inferences
- Keep MuseTree for quick mood boards if Ali likes it. It may be worth uninstalling to free disk space or RAM, but that is Ali's choice (ask first). The SD 1.5 limit means quality and layout control are far below Qwen-Image or Z-Image.

### Gaps
- I found no source on what "AI Image Agent_ROCm" is exactly, which ROCm version it bundles, or whether other apps can reuse its runtime. It needs a check on the laptop itself (Programs list or install folder).
- Amuse (AMD/TensorStack, included in the AI Bundle): not researched in depth. It is believed to use ONNX/DirectML rather than ROCm and to focus on SD-family models (not verified in this session).
