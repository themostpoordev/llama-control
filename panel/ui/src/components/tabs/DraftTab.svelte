<script>
  import { Zap } from '@lucide/svelte'
  import { app } from '../../lib/state.svelte.js'
</script>

<div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-3">
  <div>
    <div class="field-label">Spec type</div>
    <select class="select" bind:value={app.config.spec_type} onchange={() => app.scheduleSave()}>
      <option value="draft-dflash">draft-dflash (auto detect)</option>
      <option value="draft-dflash2">draft-dflash2</option>
      <option value="none">none (ปิด draft)</option>
    </select>
  </div>
  <div class="xl:col-span-2">
    <div class="field-label">Draft model (ไฟล์ GGUF ใดก็ได้)</div>
    <select class="select" bind:value={app.config.draft_model} onchange={() => app.scheduleSave()}>
      {#each app.draftOptions as opt (opt.value)}<option value={opt.value}>{opt.label}</option>{/each}
    </select>
    <div class="hint">พบ draft อัตโนมัติจากโฟลเดอร์โมเดล + `llama.cpp-tuned/models` (ไฟล์ชื่อ draft/dflash)</div>
  </div>
  <div>
    <div class="field-label">Draft layers (ngl)</div>
    <input class="input" type="number" min="0" bind:value={app.config.draft_ngl} oninput={() => app.scheduleSave()} />
  </div>
  <div>
    <div class="field-label">Draft n-max</div>
    <input class="input" type="number" min="0" bind:value={app.config.draft_n_max} oninput={() => app.scheduleSave()} />
  </div>
  <div>
    <div class="field-label">Draft sampling</div>
    <select class="select" bind:value={app.config.draft_sampling} onchange={() => app.scheduleSave()}>
      <option value="probabilistic">probabilistic</option><option value="greedy">greedy</option>
    </select>
  </div>
  <div>
    <div class="field-label">Draft p-min</div>
    <input class="input" type="number" min="0" max="1" step="0.01" bind:value={app.config.draft_p_min} oninput={() => app.scheduleSave()} />
  </div>
</div>

<details class="adv">
  <summary>ขั้นสูง: draft token logic</summary>
  <div class="adv-body grid gap-x-4 gap-y-3.5 sm:grid-cols-3">
    <div>
      <div class="field-label">Draft n-min</div>
      <input class="input" type="number" min="0" bind:value={app.config.spec_draft_n_min} oninput={() => app.scheduleSave()} />
      <div class="hint">จำนวน draft ขั้นต่ำ (ค่าเริ่มต้น 0)</div>
    </div>
    <div>
      <div class="field-label">Draft n-ubatch</div>
      <input class="input" type="number" min="0" bind:value={app.config.spec_draft_n_ubatch} oninput={() => app.scheduleSave()} />
      <div class="hint">0 = ใช้ ubatch เดียวกับ main (ลดได้ถ้า VRAM ตึง)</div>
    </div>
    <div>
      <div class="field-label">Draft p-split</div>
      <input class="input" type="number" min="0" max="1" step="0.01" bind:value={app.config.spec_draft_p_split} oninput={() => app.scheduleSave()} />
      <div class="hint">ค่าเริ่มต้น 0.10</div>
    </div>
  </div>
</details>

<div class="card-soft mt-4 px-3.5 py-2.5 text-[11.5px] leading-relaxed t-muted">
  <Zap size={12} class="mr-1 inline -translate-y-px t-accent" />
  draft-dflash จะตรวจหัว draft-dflash2 ให้อัตโนมัติ; ถ้าไม่ใช้ draft เลือก spec type = none — ระบบแนะนำ draft ให้จากชื่อโมเดล (เช่น Muse → DFlash2-Muse-Glimmer)
</div>
