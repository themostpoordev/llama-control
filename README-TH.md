<img src="assets/icon.png" alt="Llama Control logo" width="112" height="112" />

# Llama Control

แผงควบคุม llama.cpp แบบเว็บที่รันอยู่ในเครื่องคนเดียว เอาไว้ดูรายการโมเดล GGUF บันทึกค่าตั้งแยกแต่ละโมเดล เก็บ sampling preset สั่งรันและหยุด llama-server ดู log และเช็กอัปเดต engine

ตัว backend เป็น Rust binary ไฟล์เดียว ไม่ใช้ crate ภายนอก ตัวหน้าเว็บเขียนด้วย Svelte แล้ว build รวมเป็น HTML ไฟล์เดียวฝังเข้าไปใน binary นั้น Python กับ Node ใช้แค่ตอน build หน้าเว็บครั้งแรก

[English](./README.md) | ไทย

![หน้าตา Llama Control](docs/screenshot.png)

## ทำอะไรได้บ้าง

- สแกนหาไฟล์ GGUF ในโฟลเดอร์โมเดล อ่าน architecture กับ context length จากหัวไฟล์ รวมไฟล์ split shard และรองรับโมเดลที่มีหรือไม่มี mmproj
- หา draft model จากโฟลเดอร์โมเดล และแนะนำตัวที่ชื่อตรงกัน
- จำค่าตั้งของแต่ละโมเดลแยกกัน เช่น context, GPU layers, KV cache, ค่า MoE และค่าตั้ง draft
- สร้าง แก้ไข และลบ sampling preset สำหรับ temperature, top-p, top-k, min-p และ repeat penalty
- ดู log ของ llama-server และ log ของการอัปเดตแบบสด
- เทียบ commit ของ engine ที่ติดตั้งอยู่กับ master ของ llama.cpp แล้วเปิดหน้าต่างรายละเอียดที่แสดง commit, ไฟล์ที่เปลี่ยน และ patch จาก GitHub กดอัปเดตแล้วจะรัน `update-llama.sh` ในแผงนี้เลย หน้า Check และ Update ตรวจจับ tools จาก `ENGINE_TOOLS` ใน `update-llama.sh` รวมกับไฟล์ `bin/llama-*` ที่มีอยู่ แสดงสถานะทุกตัว และ update.log บันทึกทีละ tool
- เปิดมาก่อนด้วยหน้าเลือกโมเดล แล้วค่อยแสดง config เป็นแท็บ Engine & GPU, Draft, Sampling, Advanced และ Config & Presets
- ค่า config ที่แก้จะยังอยู่ในหน่วยความจำจนกว่าจะกด Save (Ctrl+S) กด Discard เพื่อย้อนกลับค่าเดิม และถ้าเปลี่ยนโมเดลระหว่างยังไม่เซฟจะมีคำถามก่อน จึงไม่เขียน profile ทับเงียบ ๆ
- แท็บ Config & Presets ใช้ download, import และ reset ไฟล์ config.json, profiles.json, presets.json พร้อมรายการ saved config และ sampling preset ที่กด Use เพื่อใช้กับโมเดลที่เลือก แล้วกด Save เพื่อบันทึก หรือลบรายการนั้น
- ตั้งค่า engine, MoE, draft, sampler, DRY, XTC, Mirostat, dynamic temperature, adaptive-p, RoPE, YaRN และหน่วยความจำ แยกหัวข้อชัดเจน และมีช่อง extra arguments ใส่ flag อื่นของ llama-server ได้ทุกตัว
- คอยดูการเชื่อมต่อจากหน้าเว็บ ปิดหน้าต่างแล้ว llama-server กับ panel จะหยุดเองในประมาณ 12 วินาที ถ้าย่อหน้าต่างไว้จะยังรันต่อ ถ้ากำลังอัปเดตอยู่จะรอให้เสร็จก่อน
- bind แค่ 127.0.0.1 และรับเฉพาะ request ที่ Host เป็น 127.0.0.1 หรือ localhost ตามพอร์ตของ panel ส่วน POST จะปฏิเสธ Origin ข้ามโดเมนและต้องเป็น application/json
- มีไฟล์ launcher สำหรับหน้าเดสก์ท็อป เปิด UI ในหน้าต่าง Chrome

## โครงสร้างโค้ด

Backend Rust อยู่ใน `panel/src`

```
main.rs     จุดเริ่มโปรแกรม
paths.rs    path และค่าคงที่
json.rs     JSON parser เล็ก ๆ และการ escape string
config.rs   โครงสร้าง config, profile ต่อโมเดล, sampling preset
models.rs   สแกน GGUF, อ่าน metadata, split shard, mmproj, draft
engine.rs   จัดการ process llama-server, สร้าง command, ข้อมูลฮาร์ดแวร์
update.rs   เช็กอัปเดต, GitHub changelog, ตัวรัน update
logs.rs     อ่านท้าย log และล้าง ANSI
web.rs      HTTP route, SSE heartbeat, ตัวปิดเมื่อไม่มีคนใช้
```

Frontend อยู่ใน `panel/ui/src` โดย helper อยู่ที่ `lib` หน้าเลือกโมเดลกับ layout อยู่ใน `components` และ config แต่ละหัวข้ออยู่ใน `components/sections`

## สิ่งที่ต้องมี

- Linux x86_64 ทดสอบบน CachyOS กับ NVIDIA driver 580.196.11
- การ์ด NVIDIA `update-llama.sh` build สำหรับ compute capability 8.6 เป็นค่าเริ่มต้น ถ้าใช้การ์ดรุ่นอื่นให้ตั้ง `LLAMA_CUDA_ARCH` เช่น `86-real` หรือแก้ `CMAKE_CUDA_ARCHITECTURES` ใน script
- `git`, `curl`, `bsdtar`, `ninja`, `g++`, `rustc`, `node`, `npm`
- อินเทอร์เน็ตตอน build engine ครั้งแรกและตอนเช็กอัปเดต ตัว build จะโหลด CUDA, CCCL, CMake และ source ของ llama.cpp
- Chrome หรือ Chromium สำหรับหน้าต่างแอป ถ้าไม่มีจะใช้ `xdg-open`

## โครงสร้างโฟลเดอร์

ค่าเริ่มต้น panel จะมองหาโมเดลในโฟลเดอร์ `models` ที่อยู่ข้างกัน ถ้าอยากเพิ่มโฟลเดอร์อื่นตั้ง `LLAMA_MODEL_DIRS`

```
LLM_Ai/
  models/
  llama.cpp-tuned/
  llama.cpp-tuned/models/
```

โมเดลวางไว้ในโฟลเดอร์ย่อยอะไรก็ได้ใต้ `models` ส่วน draft model แยกวางไว้ที่ `llama.cpp-tuned/models` ได้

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

# unit test ถ้าต้องการรัน
cd panel
rustc --test src/main.rs -o /tmp/panel_tests
/tmp/panel_tests
cd ..
```

`update-llama.sh` pin `cuda-13.5.1-1-x86_64.pkg.tar.zst` กับ `cccl-3.6.1-1-any.pkg.tar.zst` จาก `geo.mirror.pkgbuild.com`, CMake 4.5.2 และ SHA256 ของแต่ละไฟล์ ตัว build ใช้ llama.cpp master เป็นค่าเริ่มต้น ตั้ง `LLAMA_CPP_COMMIT=<commit>` เพื่อ pin commit และ `LLAMA_CUDA_ARCH` เพื่อเปลี่ยน CUDA architecture จาก `86-real` ไฟล์ package จะถูกแตกในโฟลเดอร์ชั่วคราว ไม่ลงทั้งระบบ ก่อนแทนไฟล์ script จะสำรอง `bin/` เดิมไว้ที่ `backup/engine-bin/<timestamp>-<commit>/` และเก็บไว้ 3 ชุดล่าสุด ใช้ `./update-llama.sh --rollback` เพื่อคืน binary ชุดล่าสุด ถ้า upstream เปลี่ยนชื่อ package หรือ CMake flag ให้แก้ค่าที่ต้น script ก่อน build script จะหยุด llama-server ที่รันอยู่ก่อนแทนไฟล์

`panel/Cargo.toml` ใช้ build Rust ตัวเดียวกันผ่าน Cargo (`cargo test --manifest-path panel/Cargo.toml`, `cargo build --release --manifest-path panel/Cargo.toml`) ส่วน GitHub Actions รัน build UI, Rust test และ release build ใน `.github/workflows/ci.yml`

`update-llama.sh` จะ build เครื่องมือ quantize และ evaluation เพิ่มด้วย — `llama-imatrix`, `llama-quantize`, `llama-perplexity`, `llama-export-lora`, `llama-gguf-split` และ `llama-tokenize` — และ copy GGUF converters (`convert_hf_to_gguf.py`, `convert_lora_to_gguf.py`, `conversion/`, `gguf-py/`) ไว้ใน `converters/`

repo นี้ไม่มี binary ของ engine, CUDA library หรือไฟล์โมเดล

## วิธีรัน

```bash
./launch-control.sh
LLAMA_NO_OPEN=1 ./launch-control.sh
./stop-muse.sh
fish run-muse.fish
```

`launch-control.sh` เปิด panel ที่ port 8090 แล้วเปิดหน้าต่าง Chrome ถ้าใส่ `LLAMA_NO_OPEN=1` จะเปิดแค่ panel `stop-muse.sh` ใช้หยุด llama-server ส่วน `run-muse.fish` รัน engine กับ chat UI ในตัวที่ port 8080 โดยไม่ใช้ panel ถ้าใช้โมเดลอื่นให้แก้ path ใน script

UI ของ panel อยู่ที่ `http://127.0.0.1:8090` หลังโหลดโมเดลแล้ว chat UI จะอยู่ที่ `http://127.0.0.1:8080`

รัน `./install-desktop.sh` เพื่อติดตั้ง `llama-control.desktop` ลงหน้าเดสก์ท็อปและ app menu ด้วย path ของ checkout นี้

## ไฟล์ที่บันทึกไว้

| ไฟล์ | เก็บอะไร |
|---|---|
| `panel/config.json` | ค่าโหลดปัจจุบัน |
| `panel/profiles.json` | ค่าโหลดของแต่ละโมเดล |
| `panel/presets.json` | sampling preset |
| `logs/server.log` | log ล่าสุดของ llama-server |
| `logs/update.log` | log ล่าสุดของ update script |
| `logs/panel.log` | log ตอนเริ่ม panel |

ไฟล์พวกนี้อยู่ใน `.gitignore` ลบออกได้ถ้าอยากเริ่มใหม่

## ข้อจำกัด

- llama.cpp โหลดได้เฉพาะ GGUF ไม่รองรับ safetensors โดยตรง
- panel รันบน Linux อย่างเดียว เพราะอ่าน `/proc/meminfo`, เรียก `nvidia-smi` และใช้ Chrome หรือ `xdg-open`
- ค่าของ GPU อัปเดตทุก 4 วินาที ค่า RAM แสดงเป็น used/total คำนวณจาก `/proc/meminfo` เป็น total ลบด้วย free, buffers, cache และ reclaimable
- ตัวเช็กอัปเดตใช้ `git ls-remote` ส่วน changelog ใช้ GitHub compare API แบบไม่ login จึงติด rate limit ได้
- ข้อความใน UI เป็นภาษาอังกฤษ
- license เป็น MIT อยู่ใน `LICENSE`

## ค่าที่วัดบนเครื่องนี้

วัดจาก prompt กับ seed ชุดเดียว สร้าง 256 tokens 3 รอบ บนเครื่อง RTX 3060 กับ i5-12400F:

| Engine | Generation | Prompt eval |
|---|---:|---:|
| LM Studio bundled llama.cpp b13632 | 30.36 tok/s | 214.9 tok/s |
| Local build จาก llama.cpp 7635c1f | 30.90 tok/s | 297.4 tok/s |

ตัว build ใช้ CUDA 13.5.1, `sm_86-real` และ `-march=native` ตัวเลขชุดนี้วัดตอน build `7635c1f` ตอนนี้ engine อยู่ที่ `fb64e15` ยังไม่ได้วัดซ้ำ ความเร็ว decode ติด memory bandwidth ความเร็วจึงต่างกันไม่มาก ส่วน prompt eval ดีขึ้นกว่า

ค่าในรอบวัดคือ context 131072, GPU layers 99, Flash Attention on, unified KV, KV f16, threads 8, batch 256, ubatch 128, หนึ่ง slot, reasoning effort `xhigh`, temperature 0.7, top-k 40, top-p 0.95, min-p 0, repeat penalty 1.05 และ draft-dflash กับ `DFlash2-Muse-Glimmer-1.5-30B-LowVRAM-L3.gguf` ที่ n-max 4

ค่าที่วัดของ panel บนเครื่องเดียวกัน: ตั้งแต่เริ่มโปรแกรมจนรับ connection ได้ประมาณ 9 ms, คำขอ `/api/state` ครั้งแรกประมาณ 0.7 ms, หลังอุ่นเครื่องคำขอ `/api/state` บน connection เดิมเฉลี่ยประมาณ 0.1 ms และตอน idle panel ใช้ RAM ประมาณ 3.3 MB RSS ขณะเปิดหน้าเว็บไว้ config, profile, preset และ metadata ของโมเดลเก็บในหน่วยความจำและอัปเดตอยู่เบื้องหลัง

### เปิดแอปและความเร็วตอบสนอง

ค่าชุดนี้เทียบ Llama Control กับ LM Studio 0.4.32 บนเครื่องเดียวกัน โดยเป็น warm start หลังอุ่นเครื่องหนึ่งรอบ หน้า UI ของ Llama Control รันใน Chrome ส่วน LM Studio รันเป็น Electron app

| รายการวัด | Llama Control | LM Studio 0.4.32 |
|---|---:|---:|
| backend พร้อมรับ HTTP หลังเริ่มโปรแกรม | 9–15 ms | ไม่ได้วัดแยก |
| UI process ติดต่อได้ทาง DevTools | 0.26–0.28 s | 2.19–2.30 s |
| หน้า UI หลักพร้อมใช้งาน | 0.30–0.32 s | 3.02–3.14 s |
| ตอบสนอง API จากหน้า UI | 1.0–2.1 ms (`/api/state`) | ไม่ได้วัด |
| คลิกถึง DOM เปลี่ยนครั้งแรก | 12–17 ms | 12.8 ms (sidebar toggle) |
| คลิกการ์ดโมเดลถึงหน้ากำหนดค่า | 113–133 ms | ไม่ได้วัด |

ในรอบสะอาดหลังแก้ security ค่า proportional memory (PSS) ตอน idle อยู่ประมาณ 0.50 GB สำหรับ panel + Chrome process tree ของ Llama Control (panel service อย่างเดียวประมาณ 3.3 MB RSS) และประมาณ 0.84 GB สำหรับ process tree ของ LM Studio (summed RSS ประมาณ 1.28 GB เพราะหน้า shared ถูกนับซ้ำต่อ process) และได้ลบ LM Studio ออกจากเครื่องหลังทดสอบ

## License

MIT ดูไฟล์ [LICENSE](./LICENSE)

## เครดิต

สร้างบน [llama.cpp](https://github.com/ggml-org/llama.cpp) ไอคอนมาจาก [Lucide](https://lucide.dev)
