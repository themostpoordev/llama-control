<script>
  import { Box, Sparkles } from '@lucide/svelte'
  import { app } from '../../lib/state.svelte.js'
  import { fmtBytes, shortPath, quantFromName } from '../../lib/format.js'

  let model = $derived(app.selectedModel)
  let ctxLabel = $derived(model?.context_length
    ? (model.context_length >= 1048576
        ? (model.context_length / 1048576).toFixed(1) + 'M'
        : (model.context_length / 1024).toFixed(0) + 'K')
    : '—')
</script>

<section class="card p-4 sm:p-5">
  <div class="section-head">
    <h2 class="section-title">Model and Vision</h2>
    <span class="section-desc">Model file, vision projector, and detected metadata</span>
  </div>
  <div class="grid gap-4 sm:grid-cols-2">
    <div class="sm:col-span-2">
      <label class="field-label" for="model-path"><Box size={12} /> Model file (GGUF)</label>
      <input id="model-path" class="input font-mono !text-[11px]" readonly value={shortPath(app.config.model)} />
    </div>
    <div>
      <label class="field-label" for="mmproj-select"><Sparkles size={12} /> mmproj (vision projector)</label>
      <select id="mmproj-select" class="select" bind:value={app.config.mmproj} onchange={() => app.scheduleSave()}>
        {#each app.mmprojOptions as opt (opt.value)}
          <option value={opt.value}>{opt.label}</option>
        {/each}
      </select>
      <div class="hint">
        {#if model && !model.has_mmproj}
          This model has no mmproj file. It runs as text-only and cannot take images.
        {:else}
          Optional projector for image input. Pick a file from the same folder as the model.
        {/if}
      </div>
    </div>
    <div>
      <div class="field-label">mmproj offload</div>
      <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
        <input type="checkbox" class="checkbox" bind:checked={app.config.mmproj_offload} onchange={() => app.scheduleSave()} />
        Offload mmproj to GPU (--mmproj-offload)
      </label>
      <div class="hint">Default keeps mmproj on CPU (--no-mmproj-offload) to save VRAM.</div>
    </div>
    {#if model}
      <div class="card-soft sm:col-span-2 flex flex-wrap items-center gap-x-5 gap-y-1.5 px-3.5 py-2.5 text-[11.5px] t-muted">
        <span><span class="t-dim">Folder</span> <span class="font-mono t-ink">{model.folder}</span></span>
        <span><span class="t-dim">Size</span> <span class="t-ink">{fmtBytes(model.size)}</span></span>
        <span><span class="t-dim">Quant</span> <span class="t-accent-strong">{quantFromName(model.name) || '—'}</span></span>
        <span><span class="t-dim">Arch</span> <span class="font-mono t-ink">{model.arch || '—'}</span></span>
        <span><span class="t-dim">Model context</span> <span class="font-mono t-ink">{ctxLabel}</span></span>
        <span><span class="t-dim">Vision</span> <span class={model.has_mmproj ? 't-ok' : 't-dim'}>{model.has_mmproj ? `${model.mmprojs?.length || 0} mmproj` : 'text-only'}</span></span>
        {#if model.split_total}
          <span><span class="t-dim">Split</span> <span class="t-ink">{model.split_total} shards</span></span>
        {/if}
        {#if model.suggested_draft}
          <span><span class="t-dim">Suggested draft</span> <span class="font-mono t-accent-strong">{model.suggested_draft.split('/').pop()}</span></span>
        {/if}
      </div>
    {/if}
  </div>
</section>
