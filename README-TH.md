# Llama Control

แผงควบคุม llama.cpp ขนาดเล็กสำหรับรันบนเครื่องตัวเอง: เลือกโมเดล GGUF, ตั้งค่าโหลด/แซมปลิง, กดรัน, ดู log สด ๆ และเช็ก/อัปเดต engine

[English](./README.md) · **ไทย**

![หน้าตา Llama Control](docs/screenshot.png)

> ภาพหน้าจอจริงจาก UI ที่รันบนเครื่องทดสอบ (RTX 3060 12GB, i5-12400F, Linux)

## ทำอะไรได้

- **คลังโมเดล** — สแกนโฟลเดอร์ `.gguf` แบบ recursive, อ่าน metadata เบื้องต้นจาก GGUF (`arch`, `name`, context length), รวมไฟล์ split shard (`*-00001-of-0000N.gguf`), ตรวจ `mmproj` หรือแสดงเป็น text-only, ค้นหา draft model และแนะนำ draft ตามชื่อโมเดล
- **บันทึก config แยกต่อโมเดล** — จำค่าโหลดของแต่ละโมเดล (`panel/profiles.json`)
- **Sampling presets** — สร้าง / อัปเดต / ลบ preset ของ temperature, top-p, top-k, min-p, repeat penalty (`panel/presets.json`)
- **ตั้งค่าละเอียด** — ตัวเลือกหลักอยู่ด้านบน ส่วนที่ละเอียดซ่อนใน `ขั้นสูง`: Engine/GPU, MoE (`--n-cpu-moe`, `--cpu-moe`, `--n-cpu-ffn`, `--moe-cache-mib`, `--moe-cache-cpu-share`), load mode, RoPE/YaRN, draft n-min/n-ubatch/p-split, DRY, XTC, Mirostat, DynTemp, adaptive-p, seed/penalties, log verbosity, extra args
- **Log สด** — `server.log` / `update.log` (auto-scroll, คัดลอก, ล้าง)
- **เช็กอัปเดต + changelog** — เทียบ commit ที่ติดตั้งกับ `ggml-org/llama.cpp` master; modal แสดง commits, ไฟล์ที่เปลี่ยน, +/− บรรทัด, patch แบบกดดู และลิงก์ GitHub; กดอัปเดตจะรัน `update-llama.sh` และโชว์ log
- **จัดการ process** — UI ต่อ SSE heartbeat; ปิดหน้าต่างแล้ว panel จะหยุด `llama-server` และ exit เองภายใน ~12 วินาที (minimize ไม่ exit; ระหว่างอัปเดตจะรอจบก่อน)
- **ไอคอนหน้าจอ** — เปิด panel ในหน้าต่าง Chrome app-mode

## Stack

| ชั้น | เทคโนโลยี |
|---|---|
| Backend | Rust std-only (ไม่มี crate, ไม่มี Python/Node runtime) — `panel/src/*.rs` |
| Frontend | Svelte 5 (runes) + Vite 8 + Tailwind CSS v4 + `@lucide/svelte` → single-file HTML ~157KB ฝังใน Rust binary |
| Engine | llama.cpp ที่ build เองผ่าน `update-llama.sh` (CUDA, static `llama-server`) |
| Runtime | `bin/llama-panel`, `bin/llama-server`, CUDA runtime libs ใน `runtime/` |

โครงสร้าง backend:

```
panel/src/
  main.rs     entrypoint
  paths.rs    paths/constants (LLAMA_PANEL_PORT, LLAMA_MODEL_DIRS)
  json.rs     JSON parser ขนาดเล็ก + escaping (+ tests)
  config.rs   config, per-model profiles, sampling presets (+ tests)
  models.rs   ค้นหา GGUF, อ่าน metadata, split shards, mmproj, drafts
  engine.rs   จัดการ process llama-server, สร้าง command, hardware info (+ tests)
  update.rs   check update, GitHub compare changelog, update process
  logs.rs     อ่าน log tail + ล้าง ANSI
  web.rs      HTTP API, SSE heartbeat, idle watchdog
```

Frontend source: `panel/ui/src/` (`lib/` และ `components/`)

## สภาพแวดล้อมที่ทดสอบ

- Linux x86_64 (CachyOS), NVIDIA driver 580.196.11
- RTX 3060 12GB, Intel Core i5-12400F, RAM 16GB
- `update-llama.sh` build ด้วย `CMAKE_CUDA_ARCHITECTURES=86-real` — ถ้าใช้การ์ดอื่นให้แก้ flag นี้

## สิ่งที่ต้องมี (build จาก source)

repo นี้มีเฉพาะ source และ script — **ไม่มี** โมเดล, binary engine หรือ CUDA libs

- Linux x86_64, `git`, `curl`, `bsdtar`, `ninja`, `g++`, `rustc`, `node` + `npm`
- NVIDIA GPU + CUDA driver
- อินเทอร์เน็ตสำหรับ `update-llama.sh` (โหลด CUDA/CCCL/CMake/llama.cpp) และการเช็กอัปเดต/GitHub changelog
- Chrome/Chromium ถ้าต้องการหน้าต่าง app-mode (ไม่งั้นใช้ `xdg-open`)

โครงสร้างโฟลเดอร์ที่คาดไว้:

```
LLM_Ai/
  models/                 # GGUF models (มี/ไม่มี mmproj ก็ได้)
  llama.cpp-tuned/        # repo นี้
  llama.cpp-tuned/models/ # draft model เฉพาะ (เช่น DFlash)
```

## Build

```bash
# 1) Engine + runtime libs → bin/ และ runtime/
./update-llama.sh

# 2) Frontend → panel/ui/dist/index.html
cd panel/ui && npm install && npm run build && cd ../..

# 3) Rust panel (ฝัง UI)
cd panel && rustc -O -C strip=symbols -C codegen-units=1 -o ../bin/llama-panel src/main.rs && cd ..

# Unit tests
cd panel && rustc --test src/main.rs -o /tmp/panel_tests && /tmp/panel_tests && cd ..
```

`update-llama.sh` ตอนนี้ pin:
- `cuda-13.5.1-1-x86_64.pkg.tar.zst` + `cccl-3.6.1-1-any.pkg.tar.zst` จาก `geo.mirror.pkgbuild.com` (แตกใน temp ไม่ลงทั้งระบบ)
- CMake 4.5.2 portable
- `llama.cpp` master ล่าสุด (shallow clone)

ถ้า package URL หรือ CMake option ของ upstream เปลี่ยน ให้แก้ใน `update-llama.sh` — script จะหยุด `llama-server` ที่รันอยู่ก่อนติดตั้งไฟล์ใหม่

## วิธีรัน

```bash
./launch-control.sh                    # เปิด panel :8090 + หน้าต่าง Chrome
LLAMA_NO_OPEN=1 ./launch-control.sh    # เปิด panel อย่างเดียว
./stop-muse.sh                         # หยุด llama-server
fish run-muse.fish                     # รัน engine + built-in UI :8080 (แก้ model path ในสคริปต์ถ้าใช้โมเดลอื่น)
```

- Panel UI: `http://127.0.0.1:8090`
- Built-in chat UI: `http://127.0.0.1:8080` (หลังโหลดโมเดล)
- `llama-muse.desktop` ใน repo เป็น template — เปลี่ยน `/path/to/llama.cpp-tuned` เป็น path จริงก่อนคัดลอกไปหน้าจอ/app menu

ไฟล์ runtime ในเครื่อง (gitignored): `panel/config.json`, `panel/profiles.json`, `panel/presets.json`, `logs/`, `bin/`, `runtime/`, `models/`

## ข้อจำกัด (ตรงไปตรงมา)

- โมเดลต้องเป็น GGUF (รองรับ safetensors ไม่ได้โดยตรง)
- เฉพาะ Linux: อ่าน `/proc/meminfo`, เรียก `nvidia-smi`, ใช้ `/proc` และ Chrome/xdg-open
- VRAM/อุณหภูมิอัปเดตทุก ~4 วิจาก `nvidia-smi`; RAM คำนวณ `total − free − buffers − cache − reclaimable` แสดงแบบ used/total ให้ตรงกับ System Monitor
- ตัวเช็กอัปเดตใช้ `git ls-remote`; changelog ใช้ GitHub compare API แบบไม่ login (มี rate limit)
- ข้อความใน UI เป็นภาษาไทย
- ยังไม่มีไฟล์ license ใน repo

## ผลวัด (เฉพาะเครื่องนี้ ไม่ใช่ benchmark กลาง)

prompt + seed เดียวกัน, 256 tokens, 3 รอบ บนเครื่องทดสอบ RTX 3060 / i5-12400F:

| Engine | Gen (median) | Prompt eval (รอบแรก) |
|---|---:|---:|
| LM Studio bundled llama.cpp b13632 (CUDA 12.8 AVX2 generic) | 30.36 tok/s | 214.9 tok/s |
| Local build (llama.cpp 7635c1f, CUDA 13.5.1, `sm_86-real`, `-march=native`) | 30.90 tok/s | 297.4 tok/s |

วัดตอน build `7635c1f`; ต่อมาอัปเดตเป็น `6a1e889` แล้วยังไม่ได้วัดซ้ำ — decode ติด memory bandwidth จึงต่างกันน้อย ส่วน prompt eval ดีขึ้นชัดกว่า

## เครดิต

สร้างบน [llama.cpp](https://github.com/ggml-org/llama.cpp), ไอคอนจาก [Lucide](https://lucide.dev)
