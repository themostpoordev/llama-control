<script>
  import { ExternalLink, Play, RotateCw, Square } from '@lucide/svelte'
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
    {#if app.savingNote}<span class="mr-1 text-[11px] t-dim">{app.savingNote}</span>{/if}
    <button class="btn btn-primary" onclick={() => app.startEngine()} disabled={app.busyUpdate}>
      {#if app.status === 'running' || app.status === 'starting'}<RotateCw size={14} /> โหลดใหม่{:else}<Play size={14} /> โหลดและรัน{/if}
    </button>
    <button class="btn btn-danger" onclick={() => app.stopEngine()} disabled={app.busyUpdate || app.status === 'stopped'}>
      <Square size={13} /> หยุด
    </button>
    <button class="btn" onclick={() => app.openChat()} disabled={app.status !== 'running'}>
      <ExternalLink size={14} /> เปิด Chat UI
    </button>
  </div>
</div>
