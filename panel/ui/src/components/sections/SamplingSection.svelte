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
    if (!confirm(`Update preset "${name}" with the current sampling values?`)) return
    savingLocal = true
    await app.savePresetNamed(name)
    savingLocal = false
  }

  async function doDelete() {
    const name = app.config.sampling_preset
    if (!app.currentPresetExists) return
    if (!confirm(`Delete preset "${name}"?`)) return
    savingLocal = true
    await app.deletePresetNamed(name)
    savingLocal = false
  }

  function onNameKey(e) {
    if (e.key === 'Enter') { e.preventDefault(); doSave() }
    if (e.key === 'Escape') cancelSave()
  }
</script>

<section class="card p-4 sm:p-5">
  <div class="section-head">
    <h2 class="section-title">Sampling and Presets</h2>
    <span class="section-desc">Presets, reasoning, and core samplers</span>
  </div>
  <div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-3">
    <div>
      <label class="field-label" for="sampling-preset"><SlidersHorizontal size={12} /> Sampling preset</label>
      <select id="sampling-preset" class="select" bind:value={app.config.sampling_preset} onchange={() => app.onPresetChange()} disabled={savingLocal || app.presetsSaving}>
        {#each app.presets as p (p.name)}<option value={p.name}>{p.name}</option>{/each}
        <option value="__custom__">Custom</option>
      </select>
      <div class="mt-1.5 flex flex-wrap items-center gap-1.5">
        <button class="btn btn-xs" onclick={openSaveRow} disabled={savingLocal || app.presetsSaving}>Save as preset...</button>
        <button class="btn btn-xs" onclick={doOverwrite} disabled={!app.currentPresetExists || savingLocal || app.presetsSaving}>Update preset</button>
        <button class="btn btn-xs btn-danger" onclick={doDelete} disabled={!app.currentPresetExists || savingLocal || app.presetsSaving}>Delete</button>
      </div>
      {#if showSave}
        <div class="mt-2 flex items-center gap-1.5">
          <input class="input !text-[12px]" placeholder="New preset name..." bind:value={newName} onkeydown={onNameKey} aria-label="New preset name" />
          <button class="btn btn-xs btn-blue" onclick={doSave} disabled={!newName.trim() || savingLocal}><Check size={12} /> Save</button>
          <button class="btn btn-xs btn-ghost" onclick={cancelSave} aria-label="Cancel"><X size={12} /></button>
        </div>
        <div class="hint">Stores temperature, top-p, top-k, min-p, and repeat penalty as a preset.</div>
      {/if}
      <div class="hint">Presets hold sampling values only. Load configs are saved separately for each model.</div>
    </div>
    <div>
      <label class="field-label" for="reasoning-effort">Reasoning effort</label>
      <select id="reasoning-effort" class="select" bind:value={app.config.reasoning_effort} onchange={() => app.scheduleSave()}>
        <option value="xhigh">xhigh</option><option value="high">high</option>
        <option value="medium">medium</option><option value="low">low</option>
      </select>
    </div>
    <div>
      <label class="field-label" for="reasoning-budget">Reasoning budget</label>
      <input id="reasoning-budget" class="input" type="number" bind:value={app.config.reasoning_budget} oninput={() => app.scheduleSave()} />
      <div class="hint">-1 means unlimited.</div>
    </div>
    <div>
      <label class="field-label" for="temperature">Temperature</label>
      <input id="temperature" class="input" type="number" step="0.05" min="0" bind:value={app.config.temperature} oninput={() => app.onSamplingEdit()} />
    </div>
    <div>
      <label class="field-label" for="top-p">Top-p</label>
      <input id="top-p" class="input" type="number" step="0.01" min="0" max="1" bind:value={app.config.top_p} oninput={() => app.onSamplingEdit()} />
    </div>
    <div>
      <label class="field-label" for="top-k">Top-k</label>
      <input id="top-k" class="input" type="number" step="1" min="0" bind:value={app.config.top_k} oninput={() => app.onSamplingEdit()} />
    </div>
    <div>
      <label class="field-label" for="min-p">Min-p</label>
      <input id="min-p" class="input" type="number" step="0.01" min="0" max="1" bind:value={app.config.min_p} oninput={() => app.onSamplingEdit()} />
    </div>
    <div>
      <label class="field-label" for="repeat-penalty">Repeat penalty</label>
      <input id="repeat-penalty" class="input" type="number" step="0.01" min="0" bind:value={app.config.repeat_penalty} oninput={() => app.onSamplingEdit()} />
    </div>
    <div class="flex flex-col justify-end gap-1.5 pb-1">
      <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
        <input type="checkbox" class="checkbox" bind:checked={app.config.reasoning_preserve} onchange={() => app.scheduleSave()} />
        Keep reasoning across turns
      </label>
      <div class="hint">Uncheck to pass --no-reasoning-preserve and save tokens.</div>
    </div>
  </div>
</section>
