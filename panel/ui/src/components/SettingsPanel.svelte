<script>
  import { Box, Cpu, Sparkles, Terminal, Zap } from '@lucide/svelte'
  import { app } from '../lib/state.svelte.js'
  import ModelTab from './tabs/ModelTab.svelte'
  import EngineTab from './tabs/EngineTab.svelte'
  import DraftTab from './tabs/DraftTab.svelte'
  import SamplingTab from './tabs/SamplingTab.svelte'
  import AdvancedTab from './tabs/AdvancedTab.svelte'

  const tabs = [
    { id: 'model', label: 'โมเดล & Vision', icon: Box },
    { id: 'engine', label: 'Engine / GPU', icon: Cpu },
    { id: 'draft', label: 'Draft', icon: Zap },
    { id: 'sampling', label: 'Sampling & Presets', icon: Sparkles },
    { id: 'advanced', label: 'ขั้นสูง', icon: Terminal },
  ]
</script>

<div class="card overflow-hidden">
  <div class="scroll-thin tabs-bar overflow-x-auto px-3">
    {#each tabs as t (t.id)}
      {@const Icon = t.icon}
      <button class="tab-btn" class:active={app.tab === t.id} onclick={() => (app.tab = t.id)}>
        <Icon size={14} /> {t.label}
      </button>
    {/each}
  </div>
  <div class="p-4 sm:p-5">
    {#if app.tab === 'model'}
      <ModelTab />
    {:else if app.tab === 'engine'}
      <EngineTab />
    {:else if app.tab === 'draft'}
      <DraftTab />
    {:else if app.tab === 'sampling'}
      <SamplingTab />
    {:else if app.tab === 'advanced'}
      <AdvancedTab />
    {/if}
  </div>
</div>
