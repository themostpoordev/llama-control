<script>
  import {
    Check, Download, FolderOpen, LoaderCircle, RotateCcw, Trash2, Upload
  } from '@lucide/svelte'
  import { app } from '../lib/state.svelte.js'
  import { baseName, shortPath } from '../lib/format.js'

  const ORDER = ['config', 'profiles', 'presets']
  const LABELS = {
    config: {
      name: 'config.json',
      desc: 'Active load and sampling config. Press Save to write changes to disk.',
    },
    profiles: {
      name: 'profiles.json',
      desc: 'Saved load config for each model. Applied when you pick a model.',
    },
    presets: {
      name: 'presets.json',
      desc: 'Sampling presets for temperature, top-p, top-k, min-p, and repeat penalty.',
    },
  }

  let inputEl = null
  let pendingId = ''
  let busy = $state('')
  let profiles = $derived(Object.entries(app.profiles || {}))
  let presets = $derived(app.presets || [])
  let fileMap = $derived(Object.fromEntries((app.files || []).map((f) => [f.id, f])))
  let selectedName = $derived(configName(app.config.model) || 'None')

  function configName(path) {
    return baseName(path).replace(/\.gguf$/i, '')
  }

  function metaFor(id) {
    return app.files.find((f) => f.id === id) || null
  }

  function countLabel(id) {
    if (id === 'config') return '1 active config'
    if (id === 'profiles') return `${profiles.length} profile${profiles.length === 1 ? '' : 's'}`
    return `${presets.length} preset${presets.length === 1 ? '' : 's'}`
  }

  function fmtBytes(n) {
    if (n == null) return ''
    if (n < 1024) return `${n} B`
    return `${(n / 1024).toFixed(1)} KB`
  }

  function fmtModified(sec) {
    if (!sec) return 'unknown time'
    try {
      return new Date(sec * 1000).toLocaleString('en-US', {
        year: 'numeric', month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit',
      })
    } catch { return 'unknown time' }
  }

  function exportFile(id) {
    const meta = metaFor(id)
    if (!meta || !meta.content) return
    let text = meta.content
    try { text = JSON.stringify(JSON.parse(meta.content), null, 2) + '\n' } catch {}
    const blob = new Blob([text], { type: 'application/json' })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = LABELS[id]?.name || `${id}.json`
    document.body.appendChild(a)
    a.click()
    a.remove()
    setTimeout(() => URL.revokeObjectURL(url), 1000)
  }

  function pickImport(id) {
    pendingId = id
    if (inputEl) {
      inputEl.value = ''
      inputEl.click()
    }
  }

  function validateImport(id, data) {
    if (id === 'config' && (typeof data !== 'object' || data === null || Array.isArray(data))) {
      return 'config.json must contain a JSON object.'
    }
    if (id === 'profiles' && (typeof data !== 'object' || data === null || Array.isArray(data))) {
      return 'profiles.json must contain a JSON object keyed by model path.'
    }
    if (id === 'presets') {
      if (!Array.isArray(data)) return 'presets.json must contain a JSON array.'
      if (!data.length) return 'presets.json must contain at least one preset.'
      for (let i = 0; i < data.length; i++) {
        const p = data[i]
        if (!p || typeof p !== 'object' || Array.isArray(p)) return `Preset #${i + 1} must be a JSON object.`
        if (typeof p.name !== 'string' || !p.name.trim()) return `Preset #${i + 1} needs a name.`
        if (p.name.length > 60) return `Preset #${i + 1} name is longer than 60 characters.`
        if (p.name.trim() === '__custom__') return "The name '__custom__' is reserved."
      }
    }
    return ''
  }

  async function onFileChange(e) {
    const id = pendingId
    const file = e.target.files && e.target.files[0]
    e.target.value = ''
    if (!id || !file) return
    busy = id
    try {
      const text = await file.text()
      let data
      try {
        data = JSON.parse(text)
      } catch (err) {
        throw new Error(`Invalid JSON in ${file.name}: ${err.message}`)
      }
      const problem = validateImport(id, data)
      if (problem) throw new Error(problem)
      const label = id === 'profiles'
        ? `${Object.keys(data).length} saved profiles`
        : id === 'presets'
          ? `${data.length} presets`
          : 'one config'
      if (!confirm(`Replace ${LABELS[id].name} with ${label} from ${file.name}?`)) return
      await app.importFile(id, data)
      app.showAlert('ok', `Replaced ${LABELS[id].name} from ${file.name}.`)
    } catch (err) {
      app.showAlert('err', `Could not import ${LABELS[id].name}: ${err.message}`)
    } finally { busy = '' }
  }

  async function resetFile(id) {
    const prompt = id === 'config'
      ? 'Reset config.json to the built-in defaults? Current values are lost.'
      : id === 'profiles'
        ? 'Reset profiles.json to only the active model config? Other saved profiles are lost.'
        : 'Reset presets.json to the built-in presets? Custom presets are lost.'
    if (!confirm(prompt)) return
    busy = id
    try {
      await app.resetFile(id)
      app.showAlert('ok', `Reset ${LABELS[id].name}.`)
    } catch (err) {
      app.showAlert('err', `Could not reset ${LABELS[id].name}: ${err.message}`)
    } finally { busy = '' }
  }

  async function useProfile(path) {
    busy = `profile:${path}`
    try {
      await app.applyProfileToSelected(path)
      app.showAlert('ok', `Loaded config "${configName(path)}" for ${selectedName}. Press Save to store it.`)
    } catch (err) {
      app.showAlert('err', `Could not apply config: ${err.message}`)
    } finally { busy = '' }
  }

  async function removeProfile(path) {
    if (!confirm(`Delete the saved config "${configName(path)}"?`)) return
    busy = `profile:${path}`
    try {
      await app.deleteProfile(path)
      await app.refreshFiles()
      app.showAlert('ok', `Deleted saved config "${configName(path)}".`)
    } catch (err) {
      app.showAlert('err', `Could not delete profile: ${err.message}`)
    } finally { busy = '' }
  }

  async function applyPreset(name) {
    if (!app.applyPreset(name)) return
    app.showAlert('ok', `Applied preset "${name}" to ${selectedName}. Press Save to store it.`)
  }

  async function removePreset(name) {
    if (!confirm(`Delete sampling preset "${name}"?`)) return
    busy = `preset:${name}`
    try {
      await app.deletePresetNamed(name)
      await app.refreshFiles()
    } finally { busy = '' }
  }
</script>

<div>
  <div class="section-head">
    <h2 class="section-title">Config and Preset Files</h2>
    <span class="section-desc">Import, export, or reset the JSON files in the panel folder</span>
  </div>

  <div class="card-soft mb-3 flex flex-wrap items-center gap-2 px-3.5 py-2.5 text-[11.5px] t-muted">
    <span>Selected model</span>
    <span class="tag tag-blue font-mono">{selectedName}</span>
    <span class="t-dim">Saved configs and sampling presets below apply to this model.</span>
  </div>

  <div class="grid gap-3">
    {#each ORDER as id (id)}
      <div class="file-card">
        <div class="flex flex-wrap items-start justify-between gap-3">
          <div class="min-w-0 flex-1">
            <div class="flex flex-wrap items-center gap-2">
              <FolderOpen size={14} class="t-accent" />
              <span class="font-mono text-[12.5px] font-semibold t-ink">{fileMap[id]?.name || LABELS[id].name}</span>
              <span class="tag">{countLabel(id)}</span>
              {#if fileMap[id] && !fileMap[id].exists}
                <span class="tag tag-dim">not created yet</span>
              {:else if fileMap[id]}
                <span class="tag tag-dim">{fmtBytes(fileMap[id].size)}</span>
              {/if}
            </div>
            <div class="mt-1 break-all font-mono text-[10.5px] t-dim">{fileMap[id]?.path || LABELS[id].name}</div>
            <div class="mt-1.5 text-[11.5px] t-muted">{LABELS[id].desc}</div>
            {#if fileMap[id]?.modified}
              <div class="mt-1 text-[10.5px] t-dim">Last modified {fmtModified(fileMap[id].modified)}</div>
            {/if}
          </div>
          <div class="flex flex-wrap items-center gap-1.5">
            <button class="btn btn-xs" onclick={() => exportFile(id)} disabled={!fileMap[id]?.exists || !fileMap[id]?.content} title="Download this file as JSON">
              <Download size={12} /> Download
            </button>
            <button class="btn btn-xs" onclick={() => pickImport(id)} disabled={busy === id} title="Replace this file from a JSON file">
              {#if busy === id}<LoaderCircle size={12} class="spin" /> Importing...{:else}<Upload size={12} /> Import...{/if}
            </button>
            <button class="btn btn-xs btn-danger" onclick={() => resetFile(id)} disabled={busy === id} title="Reset this file">
              <RotateCcw size={12} /> Reset
            </button>
          </div>
        </div>
      </div>
    {/each}
  </div>
  <input bind:this={inputEl} type="file" accept=".json,application/json" class="hidden" onchange={onFileChange} aria-label="Choose a JSON file to import" />

  <div class="adv-group">
    <div class="flex flex-wrap items-baseline justify-between gap-2">
      <h3 class="group-title !mb-0 !border-b-0 !pb-0">Saved model configs</h3>
      <span class="hint !mt-0">Use loads the config for the selected model. Press Save to store it.</span>
    </div>
    <div class="mt-2">
      {#each profiles as [path, prof] (path)}
        <div class="file-list-row">
          <div class="min-w-0 flex-1">
            <div class="flex flex-wrap items-center gap-2">
              <span class="break-words text-[12.5px] font-medium t-ink">{configName(path)}</span>
              {#if path === app.config.model}<span class="tag tag-blue">current</span>{/if}
            </div>
            <div class="mt-0.5 break-all font-mono text-[10.5px] t-dim">{shortPath(path)}</div>
            <div class="mt-1.5 flex flex-wrap gap-1.5">
              <span class="tag">ctx {prof.context_length}</span>
              <span class="tag">ngl {prof.gpu_layers}</span>
              <span class="tag">KV {prof.cache_type_k}/{prof.cache_type_v}</span>
              <span class="tag">temp {prof.temperature}</span>
              <span class="tag tag-dim">{prof.sampling_preset || 'custom'}</span>
            </div>
          </div>
          <div class="flex flex-none items-center gap-1.5">
            <button class="btn btn-xs btn-blue" onclick={() => useProfile(path)} disabled={busy === `profile:${path}`} title={`Apply this config to ${selectedName}`} aria-label={`Use config ${configName(path)} on ${selectedName}`}>
              <FolderOpen size={12} /> Use
            </button>
            <button class="btn btn-xs btn-danger" onclick={() => removeProfile(path)} disabled={busy === `profile:${path}`} title="Delete this saved config" aria-label={`Delete saved config ${configName(path)}`}>
              <Trash2 size={12} />
            </button>
          </div>
        </div>
      {:else}
        <p class="py-4 text-[12px] t-dim">No saved model configs yet. Pick a model and change a setting to create one.</p>
      {/each}
    </div>
  </div>

  <div class="adv-group">
    <div class="flex flex-wrap items-baseline justify-between gap-2">
      <h3 class="group-title !mb-0 !border-b-0 !pb-0">Sampling presets</h3>
      <span class="hint !mt-0">Use loads the preset for the selected model. Press Save to store it.</span>
    </div>
    <div class="mt-2">
      {#each presets as p (p.name)}
        <div class="file-list-row">
          <div class="min-w-0 flex-1">
            <div class="flex flex-wrap items-center gap-2">
              <span class="text-[12.5px] font-medium t-ink">{p.name}</span>
              {#if p.name === app.config.sampling_preset}<span class="tag tag-blue">current</span>{/if}
            </div>
            <div class="mt-1 font-mono text-[10.5px] t-muted">
              temp {p.temperature} · top-p {p.top_p} · top-k {p.top_k} · min-p {p.min_p} · repeat {p.repeat_penalty}
            </div>
          </div>
          <div class="flex flex-none items-center gap-1.5">
            <button class="btn btn-xs btn-blue" onclick={() => applyPreset(p.name)} title={`Apply preset "${p.name}" to ${selectedName}`} aria-label={`Use preset ${p.name} on ${selectedName}`}>
              <Check size={12} /> Use
            </button>
            <button class="btn btn-xs btn-danger" onclick={() => removePreset(p.name)} disabled={busy === `preset:${p.name}`} title="Delete this preset" aria-label={`Delete preset ${p.name}`}>
              <Trash2 size={12} />
            </button>
          </div>
        </div>
      {:else}
        <p class="py-4 text-[12px] t-dim">No presets in presets.json. Add one from the Sampling tab or import a file.</p>
      {/each}
    </div>
  </div>
</div>
