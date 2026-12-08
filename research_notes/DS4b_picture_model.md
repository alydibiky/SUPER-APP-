# DS4b — AI picture model: licence and size (research, 2026-12-06)

Ali ticked DS4b: AI-drawn pictures for decks, **only after** a commercially safe licence is found and the size and
speed are measured on the PX13, and **the app asks before any download**. Nothing was downloaded or installed.

## Licences (checked at the source, 2026-12-06)
| Part | Licence | Checked where |
|---|---|---|
| Runner: stable-diffusion.cpp (leejet) | **MIT** | the repository's LICENSE file |
| Z-Image-Turbo (Tongyi-MAI, 6B) | **Apache-2.0** | Hugging Face model card metadata |
| FLUX.2 [klein] 4B (Black Forest Labs) | **Apache-2.0** | Hugging Face model card metadata |
| FLUX.1 [schnell] (Black Forest Labs, 12B) | **Apache-2.0** | Hugging Face model card metadata |
| NOT usable: FLUX.1 [dev], FLUX.2 [dev] | non-commercial | — |

## Size of the picture part (ready-made GGUF files from the runner's author)
| Model | Q4 | Q8 | Note |
|---|---|---|---|
| FLUX.2 [klein] 4B | 2.46 GB | 4.30 GB | smallest; **Recommended to measure first** |
| Z-Image-Turbo 6B | 3.86 GB (Q4_K) | 6.58 GB | often called the best quality for its size |
| FLUX.1 [schnell] 12B | 6.88 GB | 12.80 GB | biggest; likely too slow on a laptop |

Each also needs its text encoder and VAE files (not yet totalled; to be listed with exact sizes on the
download card before Ali is asked).

## Not measured yet (needs the real PX13)
- Seconds per 1024×576 picture, memory used, and whether it can run while the chat model is loaded.
- Plan: measure klein 4B Q4 first, then Z-Image-Turbo Q4; report "prompt → picture: N s" honestly.
- Then the app shows a download card (name, size, licence, why) and waits for Ali's tap. No tap, no download.

## Sources
- https://github.com/leejet/stable-diffusion.cpp (LICENSE: MIT; README lists Z-Image and FLUX.2-klein support)
- https://huggingface.co/Tongyi-MAI/Z-Image-Turbo · https://huggingface.co/black-forest-labs/FLUX.2-klein-4B · https://huggingface.co/black-forest-labs/FLUX.1-schnell
- https://huggingface.co/leejet/Z-Image-Turbo-GGUF · https://huggingface.co/leejet/flux.2-klein-4b-gguf · https://huggingface.co/leejet/FLUX.1-schnell-gguf
- Overview articles (not relied on for licences): https://www.bentoml.com/blog/a-guide-to-open-source-image-generation-models
