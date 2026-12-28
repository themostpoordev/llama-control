# Llama Control

A small local control panel for [llama.cpp](https://github.com/ggml-org/llama.cpp): pick a GGUF model, tune load/sampling options, run it, watch the logs, and check engine updates — without keeping a separate heavyweight app runtime around.

**English** · [ไทย](./README-TH.md)

![Llama Control UI](docs/screenshot.png)

> Screenshot from the real UI, captured on the test machine (RTX 3060 12 GB, i5-12400F, Linux).

## What it does

- **Model library** — scans a models directory recursively for `.gguf` files, reads basic GGUF metadata (`general.architecture`, `general.name`, context length), groups split shards (`*-00001-of-0000N.gguf`), detects `mmproj` files or marks a model as text-only, and discovers draft models.
- **Per-model load configs** — remembers the load configuration for each model separately (context, GPU layers, KV cache types, MoE options, draft settings, etc.) in `panel/profiles.json`.
- **Sampling presets** — create, update, and delete presets for temperature / top-p / top-k / min-p / repeat penalty, similar to LM Studio presets. Stored in `panel/presets.json`.
- **Detailed settings** — common options on top, less common ones in collapsible "advanced" sections:
  - Engine/GPU: `--gpu-layers`, `--ctx-size`, Flash Attention, KV unified, KV cache K/V types, threads, batch/ubatch, parallel slots, image tokens
  - Advanced GPU/memory: `--threads-batch`, `--load-mode`, `--act-type`, log verbosity, KV offload, SWA full, op offload, and MoE options (`--cpu-moe`, `--n-cpu-moe`, `--n-cpu-ffn`, `--moe-cache-mib`, `--moe-cache-cpu-share`)
  - Draft: draft model selector (any GGUF can be chosen; dedicated draft files are listed first and suggested by name match), ngl, n-max, sampling, p-min, n-min, n-ubatch, p-split
  - Sampling: reasoning effort/budget/preserve, core samplers, seed, penalties, typical-p, top-n-sigma, DRY, XTC, Mirostat, dynamic temperature, adaptive-p, ignore EOS, backend sampling
  - Advanced: extra args passed to `llama-server`, RoPE/YaRN fields
- **Live logs** — tails `server.log` and `update.log` with auto-scroll, copy, and clear.
- **Update check + changelog** — compares the installed engine commit with `ggml-org/llama.cpp` `master`; opening the update dialog shows commits, changed files, line counts, expandable patches, and a GitHub link. Updating runs `update-llama.sh` and streams its output into the UI.
- **Lifecycle** — the UI holds an SSE connection to the panel. If the window is closed, the panel stops `llama-server` and exits after ~12s (minimized windows keep it alive; it waits for an update to finish before exiting).
- **Desktop launcher** — a `.desktop` icon opens the panel in a Chrome app-mode window.

## Stack

| Layer | What is used |
|---|---|
| Backend | Rust, standard library only (no crates, no Python/Node runtime) — `panel/src/*.rs` |
| Frontend | Svelte 5 (runes) + Vite 8 + Tailwind CSS v4 + `@lucide/svelte`, compiled to one ~157 KB HTML file embedded in the Rust binary |
| Engine | llama.cpp built locally via `update-llama.sh` (CUDA, static `llama-server`) |
| Runtime deps | Only the compiled `llama-panel` binary, `llama-server`, and CUDA runtime libraries under `runtime/` |

Backend modules:

```
panel/src/
  main.rs     entrypoint
  paths.rs    paths/constants (LLAMA_PANEL_PORT, LLAMA_MODEL_DIRS)
  json.rs     minimal JSON parser + escaping (+ tests)
  config.rs   config model, per-model profiles, sampling presets (+ tests)
  models.rs   GGUF discovery, metadata reader, split shards, mmproj, drafts
  engine.rs   llama-server lifecycle, command builder, hardware info (+ tests)
  update.rs   update check, GitHub compare changelog, update process
  logs.rs     log tailing + ANSI cleanup
  web.rs      HTTP API, SSE heartbeat, idle watchdog
```

Frontend source lives in `panel/ui/src/` (`lib/` for API/config/format/state and `components/` for the UI pieces).

## Tested environment

- Linux x86_64 (CachyOS), NVIDIA driver 580.196.11
- NVIDIA GeForce RTX 3060 12 GB, Intel Core i5-12400F, 16 GB RAM
- The update script builds with `CMAKE_CUDA_ARCHITECTURES=86-real`. For a different GPU, change that flag in `update-llama.sh`.

## Requirements (to build from source)

This repository contains source and scripts only — it does **not** include model weights, engine binaries, or CUDA libraries.

- Linux x86_64
- `git`, `curl`, `bsdtar`, `ninja`, `g++`, `rustc` (Rust stable; std-only build), `node` + `npm` (build the UI)
- NVIDIA GPU + CUDA driver (the engine build script downloads CUDA 13.5.1 and CUDA runtime libraries)
- Internet access for `update-llama.sh` (downloads Arch CUDA/CCCL packages and a portable CMake, clones `llama.cpp` master) and for the update check / changelog
- `google-chrome` / `chromium` if you want the Chrome app-mode desktop window (otherwise `xdg-open` is used)

Expected folder layout (the panel looks for `../models` by default, or set `LLAMA_MODEL_DIRS`):

```
LLM_Ai/
  models/                 # your GGUF models (with optional mmproj files)
  llama.cpp-tuned/        # this repository
  llama.cpp-tuned/models/ # optional dedicated draft models (e.g. DFlash)
```

## Build

```bash
# 1) Build the llama.cpp engine + CUDA runtime libs into bin/ and runtime/
./update-llama.sh

# 2) Build the frontend (single-file HTML in panel/ui/dist/)
cd panel/ui
npm install
npm run build
cd ../..

# 3) Build the Rust control panel (embeds the built UI)
cd panel
rustc -O -C strip=symbols -C codegen-units=1 -o ../bin/llama-panel src/main.rs
cd ..

# Optional unit tests (JSON parser, config, RAM formula, command builder)
cd panel && rustc --test src/main.rs -o /tmp/panel_tests && /tmp/panel_tests && cd ..
```

`update-llama.sh` currently pins:
- `cuda-13.5.1-1-x86_64.pkg.tar.zst` and `cccl-3.6.1-1-any.pkg.tar.zst` from `geo.mirror.pkgbuild.com` (Arch Linux packages, extracted to a temp dir — no root install)
- CMake 4.5.2 portable
- latest `llama.cpp` `master` by shallow clone

If those package URLs or llama.cpp CMake options change, update the constants/flags at the top of `update-llama.sh`. The engine build stops a running `llama-server` before replacing binaries.

## Run

```bash
./launch-control.sh        # starts the panel (port 8090) and opens Chrome app window
LLAMA_NO_OPEN=1 ./launch-control.sh   # start the panel only
./launch-control.sh        # with LLAMA_NO_OPEN unset opens the window; existing panel is reused
```

- Panel UI: `http://127.0.0.1:8090`
- Built-in llama.cpp chat UI (after loading a model): `http://127.0.0.1:8080`
- Stop the engine manually: `./stop-muse.sh`
- Standalone engine + built-in UI: `fish run-muse.fish` (script has a Muse-specific model path at the top; edit for other models)

To put the icon on the desktop, copy `llama-muse.desktop` to your desktop/application menu and replace the `/path/to/llama.cpp-tuned` placeholders with your checkout path.

Local runtime files (all gitignored): `panel/config.json`, `panel/profiles.json`, `panel/presets.json`, `logs/`, `bin/`, `runtime/`, `models/`.

## Configuration files

| File | Purpose |
|---|---|
| `panel/config.json` | active load config (auto-saved) |
| `panel/profiles.json` | saved load config per model path |
| `panel/presets.json` | sampling presets |
| `logs/server.log` | latest llama-server output |
| `logs/update.log` | latest `update-llama.sh` output |
| `logs/panel.log` | panel startup output |

Presets and profiles are plain JSON; delete them to reset.

## Notes & limitations

- Models must be GGUF (that is what `llama-server` loads; safetensors is not supported directly).
- The panel is Linux-specific: it reads `/proc/meminfo`, calls `nvidia-smi`, and uses Chrome/xdg-open for the app window.
- Hardware display: VRAM and temperature are refreshed every 4 seconds from `nvidia-smi`; RAM is computed from `/proc/meminfo` (`used = total − free − buffers − cache − reclaimable`) and shown as used/total, matching desktop system monitors.
- The update checker uses `git ls-remote` and the unauthenticated GitHub compare API for the changelog (subject to GitHub rate limits).
- The UI text is Thai.
- There is no license file in this repository yet.

## Measured result (single machine, not a general benchmark)

Same prompt and seed, 256 generated tokens, 3 runs, on the RTX 3060 / i5-12400F test machine:

| Engine build | Generation (median) | Prompt eval (first run) |
|---|---:|---:|
| LM Studio bundled llama.cpp b13632 (CUDA 12.8, AVX2 generic) | 30.36 tok/s | 214.9 tok/s |
| Local tuned build (llama.cpp 7635c1f, CUDA 13.5.1, `sm_86-real`, `-march=native`) | 30.90 tok/s | 297.4 tok/s |

These numbers were measured on the `7635c1f` build; the engine has since been updated to `6a1e889` and was not re-benchmarked. Decode is memory-bandwidth-bound, so the generation difference is small; prompt evaluation improved more.

## Built-in llama.cpp benchmark context

- Config used for the benchmark: context 131072, GPU layers 99, Flash Attention on, KV unified, KV cache f16, threads 8, batch 256 / ubatch 128, single parallel slot, reasoning effort `xhigh`, temperature 0.7, top-k 40, top-p 0.95, min-p 0, repeat penalty 1.05, draft-dflash with `DFlash2-Muse-Glimmer-1.5-30B-LowVRAM-L3.gguf` (n-max 4, probabilistic, p-min 0).
- Draft acceptance in the test logs was roughly 0.47–0.49 depending on prompt.

## Acknowledgements

Built on top of [llama.cpp](https://github.com/ggml-org/llama.cpp). UI icons from [Lucide](https://lucide.dev).
