<script>
  import { FolderOpen, HardDrive, RefreshCw, Search } from '@lucide/svelte'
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

<aside class="card flex max-h-[calc(100vh-88px)] flex-col gap-3 self-start p-3.5 lg:sticky lg:top-[68px]">
  <div class="flex items-center justify-between">
    <h2 class="flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-[0.12em] t-muted">
      <HardDrive size={13} class="t-accent" /> Model Library
    </h2>
    <div class="flex items-center gap-1.5">
      <span class="font-mono text-[10.5px] t-dim">{filtered.length}/{app.models.length}</span>
      <button class="btn btn-xs btn-ghost !p-1" onclick={rescan} disabled={scanning} title="Rescan model folders" aria-label="Rescan model folders">
        <RefreshCw size={12} class={scanning ? 'spin' : ''} />
      </button>
    </div>
  </div>
  <div class="relative">
    <Search size={13} class="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 t-dim" />
    <input class="input !pl-7 !text-[12px]" placeholder="Search models..." bind:value={app.modelSearch} />
  </div>
  <div class="scroll-thin flex flex-col gap-2 overflow-y-auto pr-0.5">
    {#each filtered as m (m.path)}
      <button class="model-item {m.path === app.config.model ? 'selected' : ''}" onclick={() => app.selectModel(m)}>
        <div class="break-words text-[12px] font-semibold leading-snug t-ink">{m.name}</div>
        <div class="mt-1 break-all text-[10.5px] t-dim">{m.folder}</div>
        <div class="mt-2 flex flex-wrap gap-1.5">
          {#if quantFromName(m.name)}<span class="tag tag-blue">{quantFromName(m.name)}</span>{/if}
          <span class="tag">{fmtBytes(m.size)}</span>
          {#if m.arch}<span class="tag tag-dim">{m.arch}</span>{/if}
          {#if m.has_mmproj}
            <span class="tag tag-green">vision</span>
          {:else}
            <span class="tag tag-dim">text-only</span>
          {/if}
          {#if m.split_total}<span class="tag tag-dim">{m.split_total} shards</span>{/if}
        </div>
      </button>
    {:else}
      <p class="px-1 py-4 text-center text-[12px] t-dim">No .gguf models found</p>
    {/each}
  </div>
  <div class="mt-auto flex flex-col gap-2 border-t border-dashed border-line pt-2.5 text-[10.5px] leading-relaxed t-dim">
    <button class="btn btn-xs self-start" onclick={() => app.changeModel()}>All models</button>
    <div><FolderOpen size={11} class="mr-1 inline -translate-y-px" />{prettyRoot((app.modelRoots && app.modelRoots[0]) || '~/LLM_Ai/models')}</div>
    {#if app.modelRoots && app.modelRoots.length > 1}
      <div class="truncate" title={app.modelRoots.slice(1).join(', ')}>+{app.modelRoots.length - 1} more folders via LLAMA_MODEL_DIRS</div>
    {/if}
    <div>Background auto-scan · GGUF, split shards, optional mmproj</div>
  </div>
</aside>
