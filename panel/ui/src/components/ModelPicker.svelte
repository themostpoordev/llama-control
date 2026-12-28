<script>
  import { Box, FolderOpen, RefreshCw, Search } from '@lucide/svelte'
  import { app } from '../lib/state.svelte.js'
  import { fmtBytes, quantFromName } from '../lib/format.js'

  let scanning = $state(false)
  let filtered = $derived(app.models.filter((m) => {
    const q = app.modelSearch.trim().toLowerCase()
    return !q || m.name.toLowerCase().includes(q) || (m.folder || '').toLowerCase().includes(q)
  }))

  function prettyRoot(p) {
    return (p || '').replace(/^\/home\/[^/]+/, '~')
  }

  async function rescan() {
    scanning = true
    await app.rescanModels()
    scanning = false
  }
</script>

<section class="card p-5 sm:p-6">
  <div class="flex flex-wrap items-start justify-between gap-4">
    <div>
      <h2 class="text-[17px] font-semibold tracking-tight t-ink">Choose a model</h2>
      <p class="mt-1 max-w-[58ch] text-[12.5px] t-muted">Select the GGUF model to run. Load settings and sampling controls appear after selection.</p>
    </div>
    <button class="btn btn-xs" onclick={rescan} disabled={scanning}>
      <RefreshCw size={12} class={scanning ? 'spin' : ''} /> Rescan
    </button>
  </div>

  <div class="mt-4 flex flex-wrap items-center gap-3">
    <div class="relative min-w-[220px] flex-1">
      <Search size={13} class="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 t-dim" />
      <input class="input !pl-7 !text-[12px]" placeholder="Search models..." bind:value={app.modelSearch} />
    </div>
    <span class="font-mono text-[11px] t-dim">{filtered.length} of {app.models.length} models</span>
  </div>

  {#if filtered.length}
    <div class="mt-4 grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
      {#each filtered as m (m.path)}
        <button class="model-pick" onclick={() => app.selectModel(m)}>
          <div class="flex items-start justify-between gap-2">
            <span class="min-w-0 break-words text-[12.5px] font-semibold leading-snug t-ink">{m.name}</span>
            {#if quantFromName(m.name)}<span class="tag tag-blue flex-none">{quantFromName(m.name)}</span>{/if}
          </div>
          <div class="mt-1 break-all text-[10.5px] t-dim">{m.folder}</div>
          <div class="mt-3 flex flex-wrap gap-1.5">
            <span class="tag">{fmtBytes(m.size)}</span>
            {#if m.arch}<span class="tag tag-dim">{m.arch}</span>{/if}
            {#if m.has_mmproj}
              <span class="tag tag-green">vision</span>
            {:else}
              <span class="tag tag-dim">text-only</span>
            {/if}
            {#if m.split_total}<span class="tag tag-dim">{m.split_total} shards</span>{/if}
          </div>
          {#if m.suggested_draft}
            <div class="mt-2 truncate text-[10.5px] t-dim">Suggested draft: {m.suggested_draft.split('/').pop()}</div>
          {/if}
          <div class="mt-4 flex items-center gap-1.5 text-[11.5px] font-medium t-accent-strong">
            <Box size={13} /> Configure and run
          </div>
        </button>
      {/each}
    </div>
  {:else}
    <div class="mt-6 rounded-[10px] border border-dashed border-line px-4 py-8 text-center">
      <p class="text-[13px] t-muted">No GGUF models found in the model folders.</p>
      <p class="mt-1 text-[11.5px] t-dim">Add models to the folder below, then press Rescan.</p>
    </div>
  {/if}

  <div class="mt-5 border-t border-dashed border-line pt-3 text-[10.5px] leading-relaxed t-dim">
    <div><FolderOpen size={11} class="mr-1 inline -translate-y-px" />{prettyRoot((app.modelRoots && app.modelRoots[0]) || '~/LLM_Ai/models')}</div>
    {#if app.modelRoots && app.modelRoots.length > 1}
      <div class="truncate" title={app.modelRoots.slice(1).join(', ')}>+{app.modelRoots.length - 1} more folders via LLAMA_MODEL_DIRS</div>
    {/if}
    <div class="mt-0.5">Auto-scan runs in the background. Supports GGUF folders, split shards, and models without mmproj.</div>
  </div>
</section>
