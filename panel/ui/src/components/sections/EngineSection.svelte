<script>
  import { app } from '../../lib/state.svelte.js'

  const KV_TYPES = ['f16', 'bf16', 'f32', 'f8_e4m3', 'q8_0', 'q5_1', 'q5_0', 'q4_1', 'q4_0', 'iq4_nl']
</script>

<section class="card p-4 sm:p-5">
  <div class="section-head">
    <h2 class="section-title">Engine and GPU</h2>
    <span class="section-desc">Load capacity, context, cache, and threading</span>
  </div>
  <div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-3">
    <div>
      <label class="field-label" for="gpu-layers">GPU layers (ngl)</label>
      <input id="gpu-layers" class="input" type="number" bind:value={app.config.gpu_layers} oninput={() => app.scheduleSave()} />
      <div class="hint">99 offloads every layer.</div>
    </div>
    <div>
      <label class="field-label" for="context-length">Context length</label>
      <input id="context-length" class="input" type="number" step="256" bind:value={app.config.context_length} oninput={() => app.scheduleSave()} />
      <div class="hint">131072 equals 128K.</div>
    </div>
    <div>
      <label class="field-label" for="flash-attn">Flash Attention</label>
      <select id="flash-attn" class="select" bind:value={app.config.flash_attn} onchange={() => app.scheduleSave()}>
        <option value="on">on</option><option value="auto">auto</option><option value="off">off</option>
      </select>
    </div>
    <div>
      <div class="field-label">KV unified</div>
      <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
        <input type="checkbox" class="checkbox" bind:checked={app.config.kv_unified} onchange={() => app.scheduleSave()} />
        Share one KV pool (--kv-unified)
      </label>
    </div>
    <div>
      <label class="field-label" for="kv-k">KV cache K</label>
      <select id="kv-k" class="select" bind:value={app.config.cache_type_k} onchange={() => app.scheduleSave()}>
        {#each KV_TYPES as v}<option value={v}>{v}</option>{/each}
      </select>
    </div>
    <div>
      <label class="field-label" for="kv-v">KV cache V</label>
      <select id="kv-v" class="select" bind:value={app.config.cache_type_v} onchange={() => app.scheduleSave()}>
        {#each KV_TYPES as v}<option value={v}>{v}</option>{/each}
      </select>
      <div class="hint">f16 keeps full quality. q8_0 uses less VRAM.</div>
    </div>
    <div>
      <label class="field-label" for="threads">CPU threads</label>
      <input id="threads" class="input" type="number" min="1" bind:value={app.config.threads} oninput={() => app.scheduleSave()} />
    </div>
    <div>
      <label class="field-label" for="parallel">Parallel sessions</label>
      <input id="parallel" class="input" type="number" min="1" bind:value={app.config.parallel} oninput={() => app.scheduleSave()} />
    </div>
    <div>
      <label class="field-label" for="batch-size">Batch size</label>
      <input id="batch-size" class="input" type="number" min="1" bind:value={app.config.batch_size} oninput={() => app.scheduleSave()} />
    </div>
    <div>
      <label class="field-label" for="ubatch-size">UBatch size</label>
      <input id="ubatch-size" class="input" type="number" min="1" bind:value={app.config.ubatch_size} oninput={() => app.scheduleSave()} />
    </div>
    <div>
      <label class="field-label" for="image-max-tokens">Image max tokens</label>
      <input id="image-max-tokens" class="input" type="number" min="0" bind:value={app.config.image_max_tokens} oninput={() => app.scheduleSave()} />
    </div>
  </div>
</section>
