<script>
  import { Check, Copy, Eraser, Terminal } from '@lucide/svelte'
  import { app } from '../lib/state.svelte.js'

  let logPre = $state(null)

  $effect(() => {
    const _text = app.currentLog
    const auto = app.autoScroll
    if (logPre) {
      const el = logPre
      requestAnimationFrame(() => {
        if (auto && el) el.scrollTop = el.scrollHeight
      })
    }
  })
</script>

<div class="card p-4">
  <div class="mb-3 flex flex-wrap items-center gap-3">
    <div class="flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-[0.12em] t-muted">
      <Terminal size={13} class="t-accent" /> Logs
    </div>
    <div class="flex items-center gap-1">
      <button class="tab-btn tab-btn-sm {app.logName === 'server' ? 'active' : ''}" onclick={() => app.switchLog('server')}>server.log</button>
      <button class="tab-btn tab-btn-sm {app.logName === 'update' ? 'active' : ''}" onclick={() => app.switchLog('update')}>update.log</button>
    </div>
    <div class="ml-auto flex items-center gap-1.5 text-[11.5px] t-dim">
      <label class="flex cursor-pointer items-center gap-1.5">
        <input type="checkbox" class="checkbox" bind:checked={app.autoScroll} /> Auto-scroll
      </label>
      <button class="btn btn-xs btn-ghost" onclick={() => app.copyLog()}>
        {#if app.copied}<Check size={12} class="t-ok" /> Copied{:else}<Copy size={12} /> Copy{/if}
      </button>
      <button class="btn btn-xs btn-ghost" onclick={() => app.clearLog()}><Eraser size={12} /> Clear</button>
    </div>
  </div>
  <pre class="log-pre" bind:this={logPre}>{app.currentLog || 'No log output yet. Press "Load and run" to start; output appears here.'}</pre>
</div>
