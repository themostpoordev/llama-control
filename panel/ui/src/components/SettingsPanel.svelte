<script>
  import { Cpu, FolderOpen, Settings, SlidersHorizontal, Zap } from '@lucide/svelte'
  import { app } from '../lib/state.svelte.js'
  import ModelSection from './sections/ModelSection.svelte'
  import EngineSection from './sections/EngineSection.svelte'
  import DraftSection from './sections/DraftSection.svelte'
  import SamplingSection from './sections/SamplingSection.svelte'
  import AdvancedSection from './sections/AdvancedSection.svelte'
  import FilesSection from './FilesSection.svelte'

  const TABS = [
    { id: 'engine', label: 'Engine & GPU', icon: Cpu },
    { id: 'draft', label: 'Draft', icon: Zap },
    { id: 'sampling', label: 'Sampling', icon: SlidersHorizontal },
    { id: 'advanced', label: 'Advanced', icon: Settings },
    { id: 'files', label: 'Config & Presets', icon: FolderOpen },
  ]

  function onKeydown(e, idx) {
    if (!['ArrowRight', 'ArrowLeft', 'Home', 'End'].includes(e.key)) return
    e.preventDefault()
    let next = idx
    if (e.key === 'ArrowRight') next = (idx + 1) % TABS.length
    if (e.key === 'ArrowLeft') next = (idx - 1 + TABS.length) % TABS.length
    if (e.key === 'Home') next = 0
    if (e.key === 'End') next = TABS.length - 1
    app.setTab(TABS[next].id)
    const tabs = e.currentTarget.parentElement?.querySelectorAll('[role="tab"]')
    if (tabs && tabs[next]) tabs[next].focus()
  }
</script>

<div class="card min-w-0">
  <div class="tabs-bar settings-tabs" role="tablist" aria-label="Config sections">
    {#each TABS as tab, i (tab.id)}
      {@const Icon = tab.icon}
      <button
        class="tab-btn tab-btn-settings {app.activeTab === tab.id ? 'active' : ''}"
        role="tab"
        id="tab-{tab.id}"
        aria-selected={app.activeTab === tab.id}
        aria-controls="pane-{tab.id}"
        tabindex={app.activeTab === tab.id ? 0 : -1}
        onclick={() => app.setTab(tab.id)}
        onkeydown={(e) => onKeydown(e, i)}
      >
        <Icon size={14} />
        {tab.label}
      </button>
    {/each}
  </div>

  <div class="p-4 sm:p-5">
    {#if app.activeTab === 'engine'}
      <div class="tab-panel" role="tabpanel" id="pane-engine" aria-labelledby="tab-engine" tabindex="0">
        <ModelSection />
        <div class="pane-divider"></div>
        <EngineSection />
      </div>
    {:else if app.activeTab === 'draft'}
      <div class="tab-panel" role="tabpanel" id="pane-draft" aria-labelledby="tab-draft" tabindex="0">
        <DraftSection />
      </div>
    {:else if app.activeTab === 'sampling'}
      <div class="tab-panel" role="tabpanel" id="pane-sampling" aria-labelledby="tab-sampling" tabindex="0">
        <SamplingSection />
      </div>
    {:else if app.activeTab === 'advanced'}
      <div class="tab-panel" role="tabpanel" id="pane-advanced" aria-labelledby="tab-advanced" tabindex="0">
        <AdvancedSection />
      </div>
    {:else if app.activeTab === 'files'}
      <div class="tab-panel" role="tabpanel" id="pane-files" aria-labelledby="tab-files" tabindex="0">
        <FilesSection />
      </div>
    {/if}
  </div>
</div>
