<script>
  import { app } from '../../lib/state.svelte.js'
</script>

<div>
  <div class="field-label">Extra args (ส่งต่อให้ llama-server โดยตรง)</div>
  <input class="input font-mono !text-[12px]" placeholder="เช่น --log-colors off --no-mmap" bind:value={app.config.extra_args} oninput={() => app.scheduleSave()} />
  <div class="hint">ปล่อยว่างได้; ถูก split ด้วย shell quoting</div>
</div>

<details class="adv" open>
  <summary>RoPE / YaRN (ขยาย context เกินค่า native)</summary>
  <div class="adv-body grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-3">
    <div>
      <div class="field-label">RoPE scaling</div>
      <select class="select" bind:value={app.config.rope_scaling} onchange={() => app.scheduleSave()}>
        <option value="none">none (ไม่ใช้)</option>
        <option value="linear">linear</option>
        <option value="yarn">yarn</option>
      </select>
      <div class="hint">ปกติไม่ต้องแตะ — ใช้เมื่อขยาย context เกินที่โมเดลรองรับ</div>
    </div>
    <div>
      <div class="field-label">RoPE scale</div>
      <input class="input" type="number" step="0.1" min="0" bind:value={app.config.rope_scale} oninput={() => app.scheduleSave()} />
      <div class="hint">0 = ไม่ตั้ง</div>
    </div>
    <div>
      <div class="field-label">RoPE freq base</div>
      <input class="input" type="number" min="0" bind:value={app.config.rope_freq_base} oninput={() => app.scheduleSave()} />
    </div>
    <div>
      <div class="field-label">RoPE freq scale</div>
      <input class="input" type="number" step="0.01" min="0" bind:value={app.config.rope_freq_scale} oninput={() => app.scheduleSave()} />
    </div>
    <div>
      <div class="field-label">YaRN orig ctx</div>
      <input class="input" type="number" min="0" bind:value={app.config.yarn_orig_ctx} oninput={() => app.scheduleSave()} />
      <div class="hint">0 = ใช้ค่าจากโมเดล</div>
    </div>
    <div>
      <div class="field-label">YaRN ext factor</div>
      <input class="input" type="number" step="0.1" bind:value={app.config.yarn_ext_factor} oninput={() => app.scheduleSave()} />
      <div class="hint">-1 = ค่าเริ่มต้น</div>
    </div>
    <div>
      <div class="field-label">YaRN attn factor</div>
      <input class="input" type="number" step="0.1" bind:value={app.config.yarn_attn_factor} oninput={() => app.scheduleSave()} />
      <div class="hint">-1 = ค่าเริ่มต้น</div>
    </div>
    <div>
      <div class="field-label">YaRN beta slow</div>
      <input class="input" type="number" step="0.1" bind:value={app.config.yarn_beta_slow} oninput={() => app.scheduleSave()} />
      <div class="hint">-1 = ค่าเริ่มต้น</div>
    </div>
    <div>
      <div class="field-label">YaRN beta fast</div>
      <input class="input" type="number" step="0.1" bind:value={app.config.yarn_beta_fast} oninput={() => app.scheduleSave()} />
      <div class="hint">-1 = ค่าเริ่มต้น</div>
    </div>
  </div>
</details>
