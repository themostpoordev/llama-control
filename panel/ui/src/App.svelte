<script>
  import { onMount, onDestroy } from 'svelte'
  import { Activity, CircleCheck, LoaderCircle, X } from '@lucide/svelte'
  import { app } from './lib/state.svelte.js'
  import Header from './components/Header.svelte'
  import ModelPicker from './components/ModelPicker.svelte'
  import ModelSidebar from './components/ModelSidebar.svelte'
  import StatusBar from './components/StatusBar.svelte'
  import SettingsPanel from './components/SettingsPanel.svelte'
  import LogPanel from './components/LogPanel.svelte'
  import ChangesModal from './components/ChangesModal.svelte'

  onMount(() => app.init())
  onDestroy(() => app.destroy())

  function onKeydown(e) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
      e.preventDefault()
      if (app.dirty) app.saveConfigNow()
      return
    }
    if (e.key === 'Escape' && app.showChanges) app.closeChanges()
  }
</script>

<svelte:window onkeydown={onKeydown} />

{#if !app.loaded}
  <div class="grid min-h-screen place-items-center">
    <div class="flex flex-col items-center gap-3 t-muted">
      <LoaderCircle size={24} class="spin t-accent" />
      <p class="text-sm">Connecting to Llama Control...</p>
      {#if app.loadError}<pre class="max-w-xl whitespace-pre-wrap text-xs t-err">{app.loadError}</pre>{/if}
    </div>
  </div>
{:else}
  <Header />
  {#if !app.modelChosen}
    <main class="mx-auto max-w-[1180px] px-5 pb-10 pt-5">
      <ModelPicker />
    </main>
  {:else}
    <main class="mx-auto grid max-w-[1500px] gap-4 px-5 pb-8 pt-4 lg:grid-cols-[290px_minmax(0,1fr)]">
      <ModelSidebar />
      <section class="flex min-w-0 flex-col gap-4">
        <StatusBar />
        {#if app.alertMsg}
          <div class="flex items-start gap-2.5 rounded-[10px] border px-4 py-2.5 text-[12.5px]"
            style={app.alertKind === 'ok' ? 'border-color:#1f3a2a;background:#0f1a14;color:var(--ok)'
              : app.alertKind === 'warn' ? 'border-color:#4a3f22;background:#1a160f;color:var(--warn)'
              : 'border-color:#442a2a;background:#1a1111;color:var(--err)'}>
            {#if app.alertKind === 'ok'}<CircleCheck size={15} class="mt-0.5 flex-none" />
            {:else if app.alertKind === 'warn'}<LoaderCircle size={15} class="spin mt-0.5 flex-none" />
            {:else}<Activity size={15} class="mt-0.5 flex-none" />{/if}
            <span class="flex-1 leading-relaxed">{app.alertMsg}</span>
            <button class="btn btn-xs btn-ghost !p-1" onclick={() => app.hideAlert()} aria-label="Dismiss"><X size={13} /></button>
          </div>
        {/if}
        <SettingsPanel />
        <LogPanel />
      </section>
    </main>
  {/if}
  {#if app.showChanges}
    <ChangesModal />
  {/if}
{/if}
