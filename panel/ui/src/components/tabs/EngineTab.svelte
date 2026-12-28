<script>
  import { app } from '../../lib/state.svelte.js'

  const KV_TYPES = ['f16', 'bf16', 'f32', 'f8_e4m3', 'q8_0', 'q5_1', 'q5_0', 'q4_1', 'q4_0', 'iq4_nl']
</script>

<div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-3">
  <div>
    <div class="field-label">GPU layers (ngl)</div>
    <input class="input" type="number" bind:value={app.config.gpu_layers} oninput={() => app.scheduleSave()} />
    <div class="hint">99 = offload ทุกชั้น</div>
  </div>
  <div>
    <div class="field-label">Context length</div>
    <input class="input" type="number" step="256" bind:value={app.config.context_length} oninput={() => app.scheduleSave()} />
    <div class="hint">131072 = 128K</div>
  </div>
  <div>
    <div class="field-label">Flash Attention</div>
    <select class="select" bind:value={app.config.flash_attn} onchange={() => app.scheduleSave()}>
      <option value="on">on</option><option value="auto">auto</option><option value="off">off</option>
    </select>
  </div>
  <div>
    <div class="field-label">KV unified</div>
    <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
      <input type="checkbox" class="checkbox" bind:checked={app.config.kv_unified} onchange={() => app.scheduleSave()} />
      ใช้ KV pool ร่วมกัน (--kv-unified)
    </label>
  </div>
  <div>
    <div class="field-label">KV cache K</div>
    <select class="select" bind:value={app.config.cache_type_k} onchange={() => app.scheduleSave()}>
      {#each KV_TYPES as v}<option value={v}>{v}</option>{/each}
    </select>
  </div>
  <div>
    <div class="field-label">KV cache V</div>
    <select class="select" bind:value={app.config.cache_type_v} onchange={() => app.scheduleSave()}>
      {#each KV_TYPES as v}<option value={v}>{v}</option>{/each}
    </select>
    <div class="hint">f16 = คุณภาพเต็ม · q8_0 ประหยัด VRAM</div>
  </div>
  <div>
    <div class="field-label">CPU threads</div>
    <input class="input" type="number" min="1" bind:value={app.config.threads} oninput={() => app.scheduleSave()} />
  </div>
  <div>
    <div class="field-label">Parallel sessions</div>
    <input class="input" type="number" min="1" bind:value={app.config.parallel} oninput={() => app.scheduleSave()} />
  </div>
  <div>
    <div class="field-label">Batch size</div>
    <input class="input" type="number" min="1" bind:value={app.config.batch_size} oninput={() => app.scheduleSave()} />
  </div>
  <div>
    <div class="field-label">UBatch size</div>
    <input class="input" type="number" min="1" bind:value={app.config.ubatch_size} oninput={() => app.scheduleSave()} />
  </div>
  <div>
    <div class="field-label">Image max tokens</div>
    <input class="input" type="number" min="0" bind:value={app.config.image_max_tokens} oninput={() => app.scheduleSave()} />
  </div>
</div>

<details class="adv">
  <summary>ขั้นสูง: CPU / Memory / MoE</summary>
  <div class="adv-body grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-3">
    <div>
      <div class="field-label">Threads batch</div>
      <input class="input" type="number" min="0" bind:value={app.config.threads_batch} oninput={() => app.scheduleSave()} />
      <div class="hint">0 = ใช้ค่า threads เดียวกัน (--threads-batch)</div>
    </div>
    <div>
      <div class="field-label">Load mode</div>
      <select class="select" bind:value={app.config.load_mode} onchange={() => app.scheduleSave()}>
        <option value="auto">auto (ค่าเริ่มต้น)</option>
        <option value="none">none</option>
        <option value="mmap">mmap</option>
        <option value="mlock">mlock</option>
        <option value="mmap+mlock">mmap+mlock</option>
        <option value="dio">dio (DirectIO)</option>
      </select>
      <div class="hint">mlock = ล็อกโมเดลใน RAM ไม่ให้ swap</div>
    </div>
    <div>
      <div class="field-label">Activation type</div>
      <select class="select" bind:value={app.config.act_type} onchange={() => app.scheduleSave()}>
        <option value="f32">f32 (ค่าเริ่มต้น)</option><option value="bf16">bf16</option>
      </select>
    </div>
    <div>
      <div class="field-label">Log verbosity</div>
      <input class="input" type="number" min="0" max="5" bind:value={app.config.log_verbosity} oninput={() => app.scheduleSave()} />
      <div class="hint">0=generic … 3=info (ค่าเดิม) … 5=debug</div>
    </div>
    <div>
      <div class="field-label">MoE CPU layers</div>
      <input class="input" type="number" min="0" bind:value={app.config.n_cpu_moe} oninput={() => app.scheduleSave()} />
      <div class="hint">เก็บ expert ของ MoE N ชั้นแรกไว้ CPU (--n-cpu-moe)</div>
    </div>
    <div>
      <div class="field-label">MoE cache (MiB)</div>
      <input class="input" type="number" min="0" bind:value={app.config.moe_cache_mib} oninput={() => app.scheduleSave()} />
      <div class="hint">0 = ปิด; ใช้กับ expert ที่อยู่ CPU (--moe-cache-mib)</div>
    </div>
    <div>
      <div class="field-label">MoE cache CPU share</div>
      <input class="input" type="number" min="0" max="1" step="0.05" bind:value={app.config.moe_cache_cpu_share} oninput={() => app.scheduleSave()} />
      <div class="hint">0–1; สัดส่วน cache miss ที่ให้ CPU คำนวณ</div>
    </div>
    <div>
      <div class="field-label">CPU FFN layers</div>
      <input class="input" type="number" min="0" bind:value={app.config.n_cpu_ffn} oninput={() => app.scheduleSave()} />
      <div class="hint">เก็บ dense FFN N ชั้นแรกไว้ CPU (--n-cpu-ffn)</div>
    </div>
    <div class="flex flex-col justify-end gap-1.5 pb-1">
      <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
        <input type="checkbox" class="checkbox" bind:checked={app.config.kv_offload} onchange={() => app.scheduleSave()} /> KV cache on GPU
      </label>
      <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
        <input type="checkbox" class="checkbox" bind:checked={app.config.cpu_moe} onchange={() => app.scheduleSave()} /> CPU MoE ทั้งหมด (--cpu-moe)
      </label>
      <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
        <input type="checkbox" class="checkbox" bind:checked={app.config.swa_full} onchange={() => app.scheduleSave()} /> SWA full cache (--swa-full)
      </label>
      <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
        <input type="checkbox" class="checkbox" bind:checked={app.config.op_offload} onchange={() => app.scheduleSave()} /> Offload host ops (op-offload)
      </label>
    </div>
  </div>
</details>
