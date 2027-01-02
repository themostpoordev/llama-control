<img src="assets/icon.png" alt="Llama Control logo" width="112" height="112" />

# Llama Control

A local web panel for running llama.cpp on one machine. It lists the GGUF models on disk, keeps settings separate for each model, stores sampling presets, starts and stops llama-server, shows logs, and checks for engine updates.

The backend is a single Rust binary using only the standard library. The frontend is written in Svelte and compiled into one HTML file that is embedded into that binary. Python and Node are only needed once, when building the frontend.

English | [ไทย](./README-TH.md)

![Llama Control UI](docs/screenshot.png)

## Features

- Scans model folders for GGUF files, reads architecture and context length from the file header, groups split shards, and handles models with or without mmproj files.
- Finds draft models in the model folders and suggests one when the names match.
- Remembers load settings for each model, such as context length, GPU layers, KV cache type, MoE options, and draft options.
- Manages sampling presets for temperature, top-p, top-k, min-p, and repeat penalty.
- Shows live logs for llama-server and for engine updates.
- Checks the installed engine commit against llama.cpp master. The update dialog lists commits, changed files, and patches from GitHub. Pressing update runs `update-llama.sh` inside the panel. The Check and Update dialog detects the engine tools from `ENGINE_TOOLS` in `update-llama.sh` plus any `bin/llama-*` binaries found on disk, lists each tool, and logs each tool in update.log.
- Starts with a model picker, then opens the full config in tabs: Engine & GPU, Draft, Sampling, Advanced, and Config & Presets.
- Config edits stay in memory until Save (Ctrl+S). Discard restores the last saved config, and switching models with unsaved changes asks first, so profiles are not overwritten silently.
- The Config & Presets tab downloads, imports, and resets config.json, profiles.json, and presets.json. It lists saved configs and sampling presets; Use loads one for the selected model, Save stores it, and the trash button deletes an entry.
- Exposes engine, MoE, draft, sampler, DRY, XTC, Mirostat, dynamic temperature, adaptive-p, RoPE, YaRN, and memory options in clearly separated sections. An extra arguments field accepts any other llama-server flag.
- Watches the browser connection. Closing the UI stops llama-server and the panel after about 12 seconds. Minimizing the window keeps everything running. An update already in progress is allowed to finish first.
- Binds only to 127.0.0.1 and accepts requests whose Host is 127.0.0.1 or localhost on the panel port. POST routes reject cross-origin Origin headers and require application/json.
- Includes a desktop launcher that opens the UI in a Chrome app window.

## Code layout

The Rust backend lives in `panel/src`:

```
main.rs     entry point
paths.rs    path helpers and constants
json.rs     small JSON parser and string escaping
config.rs   config struct, model profiles, sampling presets
models.rs   GGUF scanning, metadata, split shards, mmproj, drafts
engine.rs   llama-server process handling, command builder, hardware info
update.rs   update check, GitHub compare changelog, update process
logs.rs     log tailing and ANSI cleanup
web.rs      HTTP routes, SSE heartbeat, idle watchdog
```

The frontend lives in `panel/ui/src`. Shared helpers are in `lib`. The model picker and layout are in `components`, and the flat config sections are in `components/sections`.

## Requirements

- Linux x86_64. It was tested on CachyOS with NVIDIA driver 580.196.11.
- An NVIDIA GPU. `update-llama.sh` builds for compute capability 8.6, so change `CMAKE_CUDA_ARCHITECTURES` in that script when using a different card.
- `git`, `curl`, `bsdtar`, `ninja`, `g++`, `rustc`, `node`, and `npm`.
- Internet access for the first engine build and for update checks. The build downloads CUDA and CCCL packages, a portable CMake, and llama.cpp source.
- Chrome or Chromium for the app window. `xdg-open` is used when neither is found.

## Folder layout

By default the panel looks for models in a sibling `models` folder. You can add more folders with the `LLAMA_MODEL_DIRS` environment variable.

```
LLM_Ai/
  models/
  llama.cpp-tuned/
  llama.cpp-tuned/models/
```

Models can sit in any subfolder under `models`. Dedicated draft models can live in `llama.cpp-tuned/models`.

## Build

```bash
./update-llama.sh

cd panel/ui
npm install
npm run build
cd ../..

cd panel
rustc -O -C strip=symbols -C codegen-units=1 -o ../bin/llama-panel src/main.rs
cd ..

# optional unit tests
cd panel
rustc --test src/main.rs -o /tmp/panel_tests
/tmp/panel_tests
cd ..
```

`update-llama.sh` pins `cuda-13.5.1-1-x86_64.pkg.tar.zst` and `cccl-3.6.1-1-any.pkg.tar.zst` from `geo.mirror.pkgbuild.com`, CMake 4.5.2, and their SHA256 checksums. It builds llama.cpp master by default; set `LLAMA_CPP_COMMIT=<commit>` to pin a commit, and `LLAMA_CUDA_ARCH` to change the CUDA architecture from `86-real`. The packages are unpacked into a temporary folder, so nothing is installed system wide. Before replacing binaries, the script copies the current `bin/` files to `backup/engine-bin/<timestamp>-<commit>/` and keeps the three newest backups. Run `./update-llama.sh --rollback` to restore the newest backup. If upstream changes package names or CMake flags, edit the constants at the top of the script. The script stops a running llama-server before replacing binaries.

`panel/Cargo.toml` provides the same Rust build for Cargo (`cargo test --manifest-path panel/Cargo.toml`, `cargo build --release --manifest-path panel/Cargo.toml`). GitHub Actions runs the UI build, Rust tests, and release build in `.github/workflows/ci.yml`.

`update-llama.sh` also builds the quantization and evaluation tools — `llama-imatrix`, `llama-quantize`, `llama-perplexity`, `llama-export-lora`, `llama-gguf-split`, and `llama-tokenize` — and copies the GGUF converters (`convert_hf_to_gguf.py`, `convert_lora_to_gguf.py`, `conversion/`, `gguf-py/`) into `converters/`.

This repository does not include engine binaries, CUDA libraries, or model files.

## Run

```bash
./launch-control.sh
LLAMA_NO_OPEN=1 ./launch-control.sh
./stop-muse.sh
fish run-muse.fish
```

`launch-control.sh` starts the panel on port 8090 and opens a Chrome app window. With `LLAMA_NO_OPEN=1` it only starts the panel. `stop-muse.sh` stops llama-server. `run-muse.fish` starts the engine and the built-in chat UI on port 8080 without the panel; edit the model paths at the top of that script if you use other models.

The panel UI is at `http://127.0.0.1:8090`. Once a model is loaded, the built-in chat UI is at `http://127.0.0.1:8080`.

Run `./install-desktop.sh` to install `llama-control.desktop` to the desktop and application menu with this checkout's path.

## Saved files

| File | Contents |
|---|---|
| `panel/config.json` | current load config |
| `panel/profiles.json` | saved load config for each model |
| `panel/presets.json` | sampling presets |
| `logs/server.log` | latest llama-server output |
| `logs/update.log` | latest update script output |
| `logs/panel.log` | panel startup output |

These files are ignored by git. Delete them to reset the panel.

## Limitations

- llama.cpp only loads GGUF files. Safetensors is not supported directly.
- The panel only runs on Linux. It reads `/proc/meminfo`, calls `nvidia-smi`, and uses Chrome or `xdg-open`.
- GPU values refresh every four seconds. RAM is shown as used over total, calculated from `/proc/meminfo` as total minus free, buffers, cache, and reclaimable memory.
- The update check uses `git ls-remote`. The changelog uses the unauthenticated GitHub compare API and can hit rate limits.
- The interface text is in English.
- The MIT license is in `LICENSE`.

## Measured on this machine

These numbers came from one prompt and seed, 256 generated tokens, three runs on the RTX 3060 and i5-12400F test machine:

| Engine | Generation | Prompt eval |
|---|---:|---:|
| LM Studio bundled llama.cpp b13632 | 30.36 tok/s | 214.9 tok/s |
| Local build from llama.cpp 7635c1f | 30.90 tok/s | 297.4 tok/s |

The local build used CUDA 13.5.1, `sm_86-real`, and `-march=native`. These runs happened on the `7635c1f` build. The engine is now on `fb64e15` and has not been measured again. Decode speed is limited by memory bandwidth, so generation speed changed little. Prompt evaluation improved more.

The test config used context 131072, GPU layers 99, Flash Attention on, unified KV, f16 KV cache, 8 threads, batch 256 and ubatch 128, one slot, reasoning effort `xhigh`, temperature 0.7, top-k 40, top-p 0.95, min-p 0, repeat penalty 1.05, and draft-dflash with `DFlash2-Muse-Glimmer-1.5-30B-LowVRAM-L3.gguf` at n-max 4.

Panel measurements on the same machine: starting the panel to accepting connections took about 9 ms, the first `/api/state` request took about 0.7 ms, warm state polls over one kept-alive connection averaged about 0.1 ms, and the idle panel process used about 3.3 MB RSS with the browser connected. Configs, profiles, presets, and model metadata stay in memory and refresh in the background.

### App launch and response

These numbers compare the Llama Control panel with LM Studio 0.4.32 on the same machine. Both were warm starts after one warm-up launch. Llama Control's UI ran in Chrome; LM Studio ran as its standalone Electron app.

| Measurement | Llama Control | LM Studio 0.4.32 |
|---|---:|---:|
| Backend HTTP ready after launch | 9–15 ms | not measured separately |
| UI process reachable (DevTools) | 0.26–0.28 s | 2.19–2.30 s |
| Main UI rendered and usable | 0.30–0.32 s | 3.02–3.14 s |
| Control API response from the UI | 1.0–2.1 ms (`/api/state`) | not measured |
| Click to first DOM update | 12–17 ms | 12.8 ms (sidebar toggle) |
| Click model card to config tabs | 113–133 ms | not measured |

In a clean run after the hardening changes, idle proportional memory (PSS) was about 0.50 GB for the Llama Control panel plus Chrome process tree (the panel service alone used about 3.3 MB RSS) and about 0.84 GB for LM Studio's process tree (summed RSS about 1.28 GB; shared pages are counted per process). LM Studio was removed from the machine after the test.

## License

MIT. See [LICENSE](./LICENSE).

## Credits

Built on top of [llama.cpp](https://github.com/ggml-org/llama.cpp). Icons come from [Lucide](https://lucide.dev).
