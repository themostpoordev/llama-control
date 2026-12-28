<script>
  import { app } from '../lib/state.svelte.js'
  import ModelSection from './sections/ModelSection.svelte'
  import EngineSection from './sections/EngineSection.svelte'
  import DraftSection from './sections/DraftSection.svelte'
  import SamplingSection from './sections/SamplingSection.svelte'
  import AdvancedSection from './sections/AdvancedSection.svelte'
</script>

<div class="flex min-w-0 flex-col gap-4">
  <ModelSection />
  <EngineSection />
  <DraftSection />
  <SamplingSection />
  <AdvancedSection />
</div>
