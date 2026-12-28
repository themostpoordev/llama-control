<script>
  import {
    Activity, CircleCheck, CloudDownload, Cpu, Download, Gauge, MemoryStick,
    RefreshCw, Thermometer
  } from '@lucide/svelte'
  import { app } from '../lib/state.svelte.js'
</script>

<header class="sticky top-0 z-30 border-b border-line bg-bg/95">
  <div class="mx-auto flex max-w-[1500px] items-center gap-4 px-5 py-2.5">
    <div class="flex min-w-0 items-center gap-3">
      <img src="/icon.svg" alt="Llama Control" class="h-9 w-9 flex-none rounded-[10px]" />
      <div class="min-w-0">
        <h1 class="text-[15.5px] font-semibold leading-tight tracking-tight t-ink">Llama Control</h1>
        <p class="truncate font-mono text-[10.5px] t-dim">tuned llama.cpp · RTX 3060 sm_86 · :8080</p>
      </div>
    </div>

    <div class="hidden flex-1 flex-wrap items-center gap-x-4 gap-y-1 pl-2 md:flex">
      {#if app.hardware?.gpu}
        <span class="inline-flex items-center gap-1.5 text-[11.5px] t-muted">
          <Cpu size={13} class="t-accent" /><span class="t-dim">GPU</span>
          <strong class="font-medium t-ink">{app.hardware.gpu.name.replace('NVIDIA GeForce ', '')}</strong>
        </span>
        <span class="inline-flex items-center gap-1.5 text-[11.5px] t-muted">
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
        <span class="inline-flex items-center gap-1.5 text-[11.5px] t-muted" title={`ว่าง ${app.hardware.ram.available_gb} GB (MemAvailable)`}>
          <MemoryStick size={13} class="t-ok" /><span class="t-dim">RAM</span>
          <strong class="font-mono font-medium t-ink">{(app.hardware.ram.used_gb ?? (app.hardware.ram.total_gb - app.hardware.ram.available_gb)).toFixed(1)}/{app.hardware.ram.total_gb} GB</strong>
        </span>
      {/if}
    </div>

    <div class="ml-auto flex flex-none items-center gap-2">
      <button
        class="badge badge-btn"
        class:badge-warn={app.updateAvailable}
        class:badge-ok={app.updateInfo && !app.updateInfo.error && !app.updateAvailable}
        class:badge-err={app.updateInfo && app.updateInfo.error && !app.updateInfo.remote}
        onclick={() => app.openChanges()}
        disabled={!app.updateInfo}
        title="คลิกเพื่อดูรายละเอียดการอัปเดต"
      >
        {#if app.updateInfo && app.updateInfo.update_available}
          <CloudDownload size={13} />
          <span class="update-pill">{app.updateInfo.local} → {app.updateInfo.remote}</span>
        {:else if app.updateInfo && !app.updateInfo.error}
          <CircleCheck size={13} />
          <span class="update-pill">ล่าสุด {app.updateInfo.local}</span>
        {:else if app.updateInfo && app.updateInfo.error && !app.updateInfo.remote}
          <Activity size={13} /><span>เช็กอัปเดตไม่ได้</span>
        {:else}
          <Activity size={13} /><span>engine …</span>
        {/if}
      </button>
      <button class="btn btn-xs" onclick={() => app.checkUpdate(true)} disabled={app.updateChecking || app.busyUpdate}>
        <RefreshCw size={12} class={app.updateChecking ? 'spin' : ''} /> เช็ก
      </button>
      <button class="btn btn-xs btn-amber" onclick={() => app.openChanges()} disabled={!app.updateAvailable || app.busyUpdate || app.updateChecking}>
        <Download size={12} /> {app.busyUpdate ? 'กำลังอัปเดต...' : 'ดูอัปเดต'}
      </button>
    </div>
  </div>
</header>
