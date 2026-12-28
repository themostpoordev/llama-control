<script>
  import { ExternalLink, Play, RotateCcw, RotateCw, Save, Square } from '@lucide/svelte'
  import { app } from '../lib/state.svelte.js'
</script>

<div class="card flex flex-wrap items-center justify-between gap-3 px-4 py-3">
  <div class="flex min-w-0 items-center gap-2.5">
    <span class={app.statusDotClass}></span>
    <div class="min-w-0">
      <div class="text-[13px] font-semibold t-ink">{app.statusLabel}</div>
      <div class="truncate font-mono text-[10.5px] t-dim">{app.statusMeta}</div>
    </div>
  </div>
  <div class="flex flex-wrap items-center gap-2">
    {#if app.dirty}
      <span class="mr-1 text-[11px] t-warn">Unsaved changes</span>
      <button class="btn btn-xs btn-ghost" onclick={() => app.discardChanges()} title="Discard unsaved changes">
        <RotateCcw size={12} /> Discard
      </button>
    {:else if app.savingNote}
      <span class="mr-1 text-[11px] t-dim">{app.savingNote}</span>
    {/if}
    <button class="btn btn-blue" onclick={() => app.saveConfigNow()} disabled={!app.dirty || app.savingNote === 'Saving...'} title="Save config and profile (Ctrl+S)">
      <Save size={13} /> {app.savingNote === 'Saving...' ? 'Saving...' : 'Save'}
    </button>
    <button class="btn btn-primary" onclick={() => app.startEngine()} disabled={app.busyUpdate}>
      {#if app.status === 'running' || app.status === 'starting'}<RotateCw size={14} /> Reload{:else}<Play size={14} /> Load and run{/if}
    </button>
    <button class="btn btn-danger" onclick={() => app.stopEngine()} disabled={app.busyUpdate || app.status === 'stopped'}>
      <Square size={13} /> Stop
    </button>
    <button class="btn" onclick={() => app.openChat()} disabled={app.status !== 'running'}>
      <ExternalLink size={14} /> Open Chat UI
    </button>
  </div>
</div>
