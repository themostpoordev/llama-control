<script>
  import {
    Activity, CircleCheck, CloudDownload, Cpu, Download, Gauge, MemoryStick,
    RefreshCw, Thermometer
  } from '@lucide/svelte'
  import { app } from '../lib/state.svelte.js'

  let gpuLabel = $derived(app.hardware?.gpu?.name?.replace('NVIDIA GeForce ', '') || 'local GPU')
</script>

<header class="sticky top-0 z-40 border-b border-line" style="background-color: var(--bg); box-shadow: 0 1px 0 rgba(255,255,255,0.02);">
  <div class="mx-auto flex max-w-[1500px] items-center gap-4 px-5 py-2.5">
    <div class="flex min-w-0 items-center gap-3">
      <img src="/icon.svg" alt="" class="h-9 w-9 flex-none rounded-[10px]" />
      <div class="min-w-0">
        <h1 class="text-[15.5px] font-semibold leading-tight tracking-tight t-ink">Llama Control</h1>
        <p class="truncate font-mono text-[10.5px] t-dim">tuned llama.cpp · {gpuLabel} · :{app.engine?.port || 8080}</p>
      </div>
    </div>

    <div class="hidden flex-1 flex-wrap items-center gap-x-4 gap-y-1 pl-2 md:flex">
      {#if app.hardware?.gpu}
        <span class="inline-flex items-center gap-1.5 text-[11.5px] t-muted">
          <Cpu size={13} class="t-accent" /><span class="t-dim">GPU</span>
          <strong class="font-medium t-ink">{app.hardware.gpu.name.replace('NVIDIA GeForce ', '')}</strong>
        </span>
        <span class="inline-flex items-center gap-1.5 text-[11.5px] t-muted" title="Used / total VRAM">
          <Gauge size={13} class="t-accent" /><span class="t-dim">VRAM</span>
          <strong class="font-mono font-medium t-ink">{(app.hardware.gpu.vram_used_mib / 1024).toFixed(1)}/{(app.hardware.gpu.vram_total_mib / 1024).toFixed(1)} GB</strong>
          <span class="h-1 w-12 overflow-hidden rounded-full bg-line">
            <span class="block h-full rounded-full" style={`width:${app.vramPct}%; background: var(--accent)`}></span>
          </span>
        </span>
        {#if app.hardware.gpu.temp_c}
          <span class="inline-flex items-center gap-1.5 text-[11.5px] t-muted">
            <Thermometer size={13} class="t-warn" /><strong class="font-mono font-medium t-ink">{app.hardware.gpu.temp_c}°C</strong>
          </span>
        {/if}
      {/if}
      {#if app.hardware?.ram}
        <span class="inline-flex items-center gap-1.5 text-[11.5px] t-muted" title={`Used / total RAM. Available: ${app.hardware.ram.available_gb} GB (MemAvailable).`}>
          <MemoryStick size={13} class="t-ok" /><span class="t-dim">RAM</span>
          <strong class="font-mono font-medium t-ink">{(app.hardware.ram.used_gb ?? (app.hardware.ram.total_gb - app.hardware.ram.available_gb)).toFixed(1)}/{app.hardware.ram.total_gb} GB</strong>
        </span>
      {/if}
    </div>

    <div class="ml-auto flex flex-none items-center gap-2">
      <button
        class="badge badge-btn {app.updateAvailable ? 'badge-warn' : (app.updateInfo && !app.updateInfo.error ? 'badge-ok' : (app.updateInfo && app.updateInfo.error && !app.updateInfo.remote ? 'badge-err' : ''))}"
        onclick={() => app.openChanges()}
        disabled={!app.updateInfo}
        title="Open update details and tool status"
      >
        {#if app.updateInfo && app.updateInfo.update_available}
          <CloudDownload size={13} />
          {#if app.updateInfo.local === app.updateInfo.remote && app.updateInfo.tools_missing?.length}
            <span class="update-pill">{app.updateInfo.tools_missing.length} tools missing</span>
          {:else}
            <span class="update-pill">{app.updateInfo.local} → {app.updateInfo.remote}{#if app.updateInfo.tools_missing?.length} · {app.updateInfo.tools_missing.length} missing{/if}</span>
          {/if}
        {:else if app.updateInfo && !app.updateInfo.error}
          <CircleCheck size={13} />
          <span class="update-pill">Up to date {app.updateInfo.local}</span>
        {:else if app.updateInfo && app.updateInfo.error && !app.updateInfo.remote}
          <Activity size={13} /><span>Check failed</span>
        {:else}
          <Activity size={13} /><span>Engine</span>
        {/if}
      </button>
      <button class="btn btn-xs" onclick={() => app.checkAndOpen()} disabled={app.updateChecking || app.busyUpdate}>
        <RefreshCw size={12} class={app.updateChecking ? 'spin' : ''} /> Check
      </button>
      <button class="btn btn-xs btn-amber" onclick={() => app.openChanges()} disabled={!app.updateAvailable || app.busyUpdate || app.updateChecking}>
        <Download size={12} /> {app.busyUpdate ? 'Updating...' : 'Update'}
      </button>
    </div>
  </div>
</header>
