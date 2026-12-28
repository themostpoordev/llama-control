<script>
  import { Check, SlidersHorizontal, X } from '@lucide/svelte'
  import { app } from '../../lib/state.svelte.js'

  let showSave = $state(false)
  let newName = $state('')
  let savingLocal = $state(false)

  function openSaveRow() {
    newName = app.config.sampling_preset && app.config.sampling_preset !== '__custom__' ? app.config.sampling_preset : ''
    showSave = true
  }
  function cancelSave() { showSave = false; newName = '' }

  async function doSave() {
    if (!newName.trim()) return
    savingLocal = true
    const ok = await app.savePresetNamed(newName)
    savingLocal = false
    if (ok) { showSave = false; newName = '' }
  }

  async function doOverwrite() {
    const name = app.config.sampling_preset
    if (!app.currentPresetExists) return
    if (!confirm(`อัปเดต preset "${name}" ด้วยค่า sampling ปัจจุบัน?`)) return
    savingLocal = true
    await app.savePresetNamed(name)
    savingLocal = false
  }

  async function doDelete() {
    const name = app.config.sampling_preset
    if (!app.currentPresetExists) return
    if (!confirm(`ลบ preset "${name}"?`)) return
    savingLocal = true
    await app.deletePresetNamed(name)
    savingLocal = false
  }

  function onNameKey(e) {
    if (e.key === 'Enter') { e.preventDefault(); doSave() }
    if (e.key === 'Escape') cancelSave()
  }
</script>

<div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-3">
  <div>
    <div class="field-label"><SlidersHorizontal size={12} /> Sampling preset</div>
    <select class="select" bind:value={app.config.sampling_preset} onchange={() => app.onPresetChange()} disabled={savingLocal || app.presetsSaving}>
      {#each app.presets as p (p.name)}<option value={p.name}>{p.name}</option>{/each}
      <option value="__custom__">Custom (แก้เอง)</option>
    </select>
    <div class="mt-1.5 flex flex-wrap items-center gap-1.5">
      <button class="btn btn-xs" onclick={openSaveRow} disabled={savingLocal || app.presetsSaving}>บันทึกเป็น preset...</button>
      <button class="btn btn-xs" onclick={doOverwrite} disabled={!app.currentPresetExists || savingLocal || app.presetsSaving}>อัปเดต preset นี้</button>
      <button class="btn btn-xs btn-danger" onclick={doDelete} disabled={!app.currentPresetExists || savingLocal || app.presetsSaving}>ลบ</button>
    </div>
    {#if showSave}
      <div class="mt-2 flex items-center gap-1.5">
        <input class="input !text-[12px]" placeholder="ชื่อ preset ใหม่..." bind:value={newName} onkeydown={onNameKey} />
        <button class="btn btn-xs btn-blue" onclick={doSave} disabled={!newName.trim() || savingLocal}><Check size={12} /> บันทึก</button>
        <button class="btn btn-xs btn-ghost" onclick={cancelSave}><X size={12} /></button>
      </div>
      <div class="hint">บันทึก temp / top-p / top-k / min-p / repeat penalty ปัจจุบันเป็น preset</div>
    {/if}
    <div class="hint">Preset เก็บเฉพาะค่า sampling — load config ต่อโมเดลถูกบันทึกอัตโนมัติแยกกัน</div>
  </div>
  <div>
    <div class="field-label">Reasoning effort</div>
    <select class="select" bind:value={app.config.reasoning_effort} onchange={() => app.scheduleSave()}>
      <option value="xhigh">xhigh</option><option value="high">high</option>
      <option value="medium">medium</option><option value="low">low</option>
    </select>
  </div>
  <div>
    <div class="field-label">Reasoning budget</div>
    <input class="input" type="number" bind:value={app.config.reasoning_budget} oninput={() => app.scheduleSave()} />
    <div class="hint">-1 = ไม่จำกัด</div>
  </div>
  <div>
    <div class="field-label">Temperature</div>
    <input class="input" type="number" step="0.05" min="0" bind:value={app.config.temperature} oninput={() => app.onSamplingEdit()} />
  </div>
  <div>
    <div class="field-label">Top-p</div>
    <input class="input" type="number" step="0.01" min="0" max="1" bind:value={app.config.top_p} oninput={() => app.onSamplingEdit()} />
  </div>
  <div>
    <div class="field-label">Top-k</div>
    <input class="input" type="number" step="1" min="0" bind:value={app.config.top_k} oninput={() => app.onSamplingEdit()} />
  </div>
  <div>
    <div class="field-label">Min-p</div>
    <input class="input" type="number" step="0.01" min="0" max="1" bind:value={app.config.min_p} oninput={() => app.onSamplingEdit()} />
  </div>
  <div>
    <div class="field-label">Repeat penalty</div>
    <input class="input" type="number" step="0.01" min="0" bind:value={app.config.repeat_penalty} oninput={() => app.onSamplingEdit()} />
  </div>
  <div class="flex flex-col justify-end gap-1.5 pb-1">
    <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
      <input type="checkbox" class="checkbox" bind:checked={app.config.reasoning_preserve} onchange={() => app.scheduleSave()} />
      เก็บ reasoning ข้ามเทิร์น (ค่าเริ่มต้น)
    </label>
    <div class="hint">ปิด = --no-reasoning-preserve (ประหยัด token)</div>
  </div>
</div>

<details class="adv">
  <summary>ขั้นสูง: seed / penalties / typical / top-n-sigma</summary>
  <div class="adv-body grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-4">
    <div>
      <div class="field-label">Seed</div>
      <input class="input" type="number" bind:value={app.config.seed} oninput={() => app.scheduleSave()} />
      <div class="hint">-1 = สุ่มทุกครั้ง</div>
    </div>
    <div>
      <div class="field-label">Repeat last-n</div>
      <input class="input" type="number" min="0" bind:value={app.config.repeat_last_n} oninput={() => app.scheduleSave()} />
      <div class="hint">ค่าเริ่มต้น 64; 0 = ปิด</div>
    </div>
    <div>
      <div class="field-label">Presence penalty</div>
      <input class="input" type="number" step="0.05" min="0" bind:value={app.config.presence_penalty} oninput={() => app.scheduleSave()} />
    </div>
    <div>
      <div class="field-label">Frequency penalty</div>
      <input class="input" type="number" step="0.05" min="0" bind:value={app.config.frequency_penalty} oninput={() => app.scheduleSave()} />
    </div>
    <div>
      <div class="field-label">Typical p</div>
      <input class="input" type="number" step="0.05" min="0" max="1" bind:value={app.config.typical_p} oninput={() => app.scheduleSave()} />
      <div class="hint">1.0 = ปิด</div>
    </div>
    <div>
      <div class="field-label">Top-n-sigma</div>
      <input class="input" type="number" step="0.1" bind:value={app.config.top_n_sigma} oninput={() => app.scheduleSave()} />
      <div class="hint">-1 = ปิด</div>
    </div>
    <div class="flex flex-col justify-end gap-1.5 pb-1">
      <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
        <input type="checkbox" class="checkbox" bind:checked={app.config.ignore_eos} onchange={() => app.scheduleSave()} /> Ignore EOS
      </label>
      <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
        <input type="checkbox" class="checkbox" bind:checked={app.config.backend_sampling} onchange={() => app.scheduleSave()} /> Backend sampling (experimental)
      </label>
    </div>
  </div>
</details>

<details class="adv">
  <summary>ขั้นสูงมาก: DRY · XTC · Mirostat · DynTemp · Adaptive-p</summary>
  <div class="adv-body space-y-5">
    <div>
      <div class="group-title">DRY (repetition)</div>
      <div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-4">
        <div>
          <div class="field-label">DRY multiplier</div>
          <input class="input" type="number" step="0.05" min="0" bind:value={app.config.dry_multiplier} oninput={() => app.scheduleSave()} />
          <div class="hint">0 = ปิด</div>
        </div>
        <div>
          <div class="field-label">DRY base</div>
          <input class="input" type="number" step="0.05" bind:value={app.config.dry_base} oninput={() => app.scheduleSave()} />
        </div>
        <div>
          <div class="field-label">DRY allowed length</div>
          <input class="input" type="number" min="0" bind:value={app.config.dry_allowed_length} oninput={() => app.scheduleSave()} />
        </div>
        <div>
          <div class="field-label">DRY penalty last-n</div>
          <input class="input" type="number" min="0" bind:value={app.config.dry_penalty_last_n} oninput={() => app.scheduleSave()} />
        </div>
      </div>
    </div>
    <div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2">
      <div>
        <div class="group-title">XTC</div>
        <div class="grid grid-cols-2 gap-3">
          <div>
            <div class="field-label">Probability</div>
            <input class="input" type="number" step="0.01" min="0" max="1" bind:value={app.config.xtc_probability} oninput={() => app.scheduleSave()} />
          </div>
          <div>
            <div class="field-label">Threshold</div>
            <input class="input" type="number" step="0.01" min="0" max="1" bind:value={app.config.xtc_threshold} oninput={() => app.scheduleSave()} />
          </div>
        </div>
      </div>
      <div>
        <div class="group-title">Mirostat</div>
        <div class="grid grid-cols-3 gap-3">
          <div>
            <div class="field-label">Mode</div>
            <select class="select" bind:value={app.config.mirostat} onchange={() => app.scheduleSave()}>
              <option value={0}>ปิด</option><option value={1}>1</option><option value={2}>2.0</option>
            </select>
          </div>
          <div>
            <div class="field-label">LR (eta)</div>
            <input class="input" type="number" step="0.01" bind:value={app.config.mirostat_lr} oninput={() => app.scheduleSave()} />
          </div>
          <div>
            <div class="field-label">Ent (tau)</div>
            <input class="input" type="number" step="0.1" bind:value={app.config.mirostat_ent} oninput={() => app.scheduleSave()} />
          </div>
        </div>
      </div>
    </div>
    <div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2">
      <div>
        <div class="group-title">Dynamic temperature</div>
        <div class="grid grid-cols-2 gap-3">
          <div>
            <div class="field-label">Range</div>
            <input class="input" type="number" step="0.05" min="0" bind:value={app.config.dynatemp_range} oninput={() => app.scheduleSave()} />
          </div>
          <div>
            <div class="field-label">Exponent</div>
            <input class="input" type="number" step="0.05" bind:value={app.config.dynatemp_exp} oninput={() => app.scheduleSave()} />
          </div>
        </div>
      </div>
      <div>
        <div class="group-title">Adaptive-p</div>
        <div class="grid grid-cols-2 gap-3">
          <div>
            <div class="field-label">Target</div>
            <input class="input" type="number" step="0.05" bind:value={app.config.adaptive_target} oninput={() => app.scheduleSave()} />
            <div class="hint">-1 = ปิด</div>
          </div>
          <div>
            <div class="field-label">Decay</div>
            <input class="input" type="number" step="0.01" min="0" max="0.99" bind:value={app.config.adaptive_decay} oninput={() => app.scheduleSave()} />
          </div>
        </div>
      </div>
    </div>
  </div>
</details>
