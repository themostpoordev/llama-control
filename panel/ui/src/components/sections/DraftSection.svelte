<script>
  import { Zap } from '@lucide/svelte'
  import { app } from '../../lib/state.svelte.js'
</script>

<section class="card p-4 sm:p-5">
  <div class="section-head">
    <h2 class="section-title">Draft</h2>
    <span class="section-desc">Speculative decoding model and sampling</span>
  </div>
  <div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-3">
    <div>
      <label class="field-label" for="spec-type">Spec type</label>
      <select id="spec-type" class="select" bind:value={app.config.spec_type} onchange={() => app.scheduleSave()}>
        <option value="draft-dflash">draft-dflash (auto-detect)</option>
        <option value="draft-dflash2">draft-dflash2</option>
        <option value="none">none (disable draft)</option>
      </select>
    </div>
    <div class="xl:col-span-2">
      <label class="field-label" for="draft-model">Draft model (any GGUF file)</label>
      <select id="draft-model" class="select" bind:value={app.config.draft_model} onchange={() => app.scheduleSave()}>
        {#each app.draftOptions as opt (opt.value)}<option value={opt.value}>{opt.label}</option>{/each}
      </select>
      <div class="hint">Drafts are found in the model folders and in llama.cpp-tuned/models.</div>
    </div>
    <div>
      <label class="field-label" for="draft-ngl">Draft layers (ngl)</label>
      <input id="draft-ngl" class="input" type="number" min="0" bind:value={app.config.draft_ngl} oninput={() => app.scheduleSave()} />
    </div>
    <div>
      <label class="field-label" for="draft-n-max">Draft n-max</label>
      <input id="draft-n-max" class="input" type="number" min="0" bind:value={app.config.draft_n_max} oninput={() => app.scheduleSave()} />
    </div>
    <div>
      <label class="field-label" for="draft-sampling">Draft sampling</label>
      <select id="draft-sampling" class="select" bind:value={app.config.draft_sampling} onchange={() => app.scheduleSave()}>
        <option value="probabilistic">probabilistic</option><option value="greedy">greedy</option>
      </select>
    </div>
    <div>
      <label class="field-label" for="draft-p-min">Draft p-min</label>
      <input id="draft-p-min" class="input" type="number" min="0" max="1" step="0.01" bind:value={app.config.draft_p_min} oninput={() => app.scheduleSave()} />
    </div>
  </div>
  <div class="card-soft mt-4 px-3.5 py-2.5 text-[11.5px] leading-relaxed t-muted">
    <Zap size={12} class="mr-1 inline -translate-y-px t-accent" />
    draft-dflash picks draft-dflash2 heads automatically. Set spec type to none when no draft is wanted. A draft is suggested when its name matches the model.
  </div>
</section>
