<script>
  import { app } from '../../lib/state.svelte.js'
</script>

<section class="card p-4 sm:p-5">
  <div class="section-head">
    <h2 class="section-title">Advanced</h2>
    <span class="section-desc">Engine, MoE, sampler, and RoPE options. Any other llama-server flag can go in Extra arguments.</span>
  </div>

  <div class="adv-group">
    <h3 class="group-title">Engine and memory</h3>
    <div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-3">
      <div>
        <label class="field-label" for="threads-batch">Threads batch</label>
        <input id="threads-batch" class="input" type="number" min="0" bind:value={app.config.threads_batch} oninput={() => app.scheduleSave()} />
        <div class="hint">0 uses the same value as threads (--threads-batch).</div>
      </div>
      <div>
        <label class="field-label" for="load-mode">Load mode</label>
        <select id="load-mode" class="select" bind:value={app.config.load_mode} onchange={() => app.scheduleSave()}>
          <option value="auto">auto</option>
          <option value="none">none</option>
          <option value="mmap">mmap</option>
          <option value="mlock">mlock</option>
          <option value="mmap+mlock">mmap+mlock</option>
          <option value="dio">dio (DirectIO)</option>
        </select>
        <div class="hint">mlock keeps the model in RAM and avoids swapping.</div>
      </div>
      <div>
        <label class="field-label" for="act-type">Activation type</label>
        <select id="act-type" class="select" bind:value={app.config.act_type} onchange={() => app.scheduleSave()}>
          <option value="f32">f32</option><option value="bf16">bf16</option>
        </select>
      </div>
      <div>
        <label class="field-label" for="log-verbosity">Log verbosity</label>
        <input id="log-verbosity" class="input" type="number" min="0" max="5" bind:value={app.config.log_verbosity} oninput={() => app.scheduleSave()} />
        <div class="hint">0 generic, 3 info, 5 debug.</div>
      </div>
      <div class="flex flex-col justify-end gap-1.5 pb-1">
        <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
          <input type="checkbox" class="checkbox" bind:checked={app.config.kv_offload} onchange={() => app.scheduleSave()} /> KV cache on GPU
        </label>
        <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
          <input type="checkbox" class="checkbox" bind:checked={app.config.swa_full} onchange={() => app.scheduleSave()} /> SWA full cache (--swa-full)
        </label>
        <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
          <input type="checkbox" class="checkbox" bind:checked={app.config.op_offload} onchange={() => app.scheduleSave()} /> Offload host ops (op-offload)
        </label>
      </div>
    </div>
  </div>

  <div class="adv-group">
    <h3 class="group-title">MoE</h3>
    <div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-3">
      <div>
        <label class="field-label" for="n-cpu-moe">MoE CPU layers</label>
        <input id="n-cpu-moe" class="input" type="number" min="0" bind:value={app.config.n_cpu_moe} oninput={() => app.scheduleSave()} />
        <div class="hint">Keep experts for the first N layers on CPU (--n-cpu-moe).</div>
      </div>
      <div>
        <label class="field-label" for="moe-cache-mib">MoE cache (MiB)</label>
        <input id="moe-cache-mib" class="input" type="number" min="0" bind:value={app.config.moe_cache_mib} oninput={() => app.scheduleSave()} />
        <div class="hint">0 disables it. Applies to experts kept on CPU (--moe-cache-mib).</div>
      </div>
      <div>
        <label class="field-label" for="moe-cache-cpu-share">MoE cache CPU share</label>
        <input id="moe-cache-cpu-share" class="input" type="number" min="0" max="1" step="0.05" bind:value={app.config.moe_cache_cpu_share} oninput={() => app.scheduleSave()} />
        <div class="hint">0 to 1. Share of cache misses computed on CPU.</div>
      </div>
      <div>
        <label class="field-label" for="n-cpu-ffn">CPU FFN layers</label>
        <input id="n-cpu-ffn" class="input" type="number" min="0" bind:value={app.config.n_cpu_ffn} oninput={() => app.scheduleSave()} />
        <div class="hint">Keep dense FFN layers on CPU for the first N layers (--n-cpu-ffn).</div>
      </div>
      <div class="flex flex-col justify-end gap-1.5 pb-1">
        <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
          <input type="checkbox" class="checkbox" bind:checked={app.config.cpu_moe} onchange={() => app.scheduleSave()} /> All MoE on CPU (--cpu-moe)
        </label>
      </div>
    </div>
  </div>

  <div class="adv-group">
    <h3 class="group-title">Draft</h3>
    <div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-3">
      <div>
        <label class="field-label" for="spec-draft-n-min">Draft n-min</label>
        <input id="spec-draft-n-min" class="input" type="number" min="0" bind:value={app.config.spec_draft_n_min} oninput={() => app.scheduleSave()} />
        <div class="hint">Minimum draft tokens. Default 0.</div>
      </div>
      <div>
        <label class="field-label" for="spec-draft-n-ubatch">Draft n-ubatch</label>
        <input id="spec-draft-n-ubatch" class="input" type="number" min="0" bind:value={app.config.spec_draft_n_ubatch} oninput={() => app.scheduleSave()} />
        <div class="hint">0 uses the same ubatch as the main model. Lower values save VRAM.</div>
      </div>
      <div>
        <label class="field-label" for="spec-draft-p-split">Draft p-split</label>
        <input id="spec-draft-p-split" class="input" type="number" min="0" max="1" step="0.01" bind:value={app.config.spec_draft_p_split} oninput={() => app.scheduleSave()} />
        <div class="hint">Default 0.10.</div>
      </div>
    </div>
  </div>

  <div class="adv-group">
    <h3 class="group-title">Sampling extras</h3>
    <div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-4">
      <div>
        <label class="field-label" for="seed">Seed</label>
        <input id="seed" class="input" type="number" bind:value={app.config.seed} oninput={() => app.scheduleSave()} />
        <div class="hint">-1 picks a random seed each run.</div>
      </div>
      <div>
        <label class="field-label" for="repeat-last-n">Repeat last-n</label>
        <input id="repeat-last-n" class="input" type="number" min="0" bind:value={app.config.repeat_last_n} oninput={() => app.scheduleSave()} />
        <div class="hint">Default 64. 0 disables it.</div>
      </div>
      <div>
        <label class="field-label" for="presence-penalty">Presence penalty</label>
        <input id="presence-penalty" class="input" type="number" step="0.05" min="0" bind:value={app.config.presence_penalty} oninput={() => app.scheduleSave()} />
      </div>
      <div>
        <label class="field-label" for="frequency-penalty">Frequency penalty</label>
        <input id="frequency-penalty" class="input" type="number" step="0.05" min="0" bind:value={app.config.frequency_penalty} oninput={() => app.scheduleSave()} />
      </div>
      <div>
        <label class="field-label" for="typical-p">Typical p</label>
        <input id="typical-p" class="input" type="number" step="0.05" min="0" max="1" bind:value={app.config.typical_p} oninput={() => app.scheduleSave()} />
        <div class="hint">1.0 disables it.</div>
      </div>
      <div>
        <label class="field-label" for="top-n-sigma">Top-n-sigma</label>
        <input id="top-n-sigma" class="input" type="number" step="0.1" bind:value={app.config.top_n_sigma} oninput={() => app.scheduleSave()} />
        <div class="hint">-1 disables it.</div>
      </div>
      <div class="flex flex-col justify-end gap-1.5 pb-1">
        <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
          <input type="checkbox" class="checkbox" bind:checked={app.config.ignore_eos} onchange={() => app.scheduleSave()} /> Ignore EOS
        </label>
        <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
          <input type="checkbox" class="checkbox" bind:checked={app.config.backend_sampling} onchange={() => app.scheduleSave()} /> Backend sampling (experimental)
        </label>
      </div>
    </div>
  </div>

  <div class="adv-group">
    <h3 class="group-title">DRY</h3>
    <div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-4">
      <div>
        <label class="field-label" for="dry-multiplier">DRY multiplier</label>
        <input id="dry-multiplier" class="input" type="number" step="0.05" min="0" bind:value={app.config.dry_multiplier} oninput={() => app.scheduleSave()} />
        <div class="hint">0 disables it.</div>
      </div>
      <div>
        <label class="field-label" for="dry-base">DRY base</label>
        <input id="dry-base" class="input" type="number" step="0.05" bind:value={app.config.dry_base} oninput={() => app.scheduleSave()} />
      </div>
      <div>
        <label class="field-label" for="dry-allowed-length">DRY allowed length</label>
        <input id="dry-allowed-length" class="input" type="number" min="0" bind:value={app.config.dry_allowed_length} oninput={() => app.scheduleSave()} />
      </div>
      <div>
        <label class="field-label" for="dry-penalty-last-n">DRY penalty last-n</label>
        <input id="dry-penalty-last-n" class="input" type="number" min="0" bind:value={app.config.dry_penalty_last_n} oninput={() => app.scheduleSave()} />
      </div>
    </div>
  </div>

  <div class="adv-group">
    <div class="grid gap-x-6 gap-y-5 sm:grid-cols-2">
      <div>
        <h3 class="group-title">XTC</h3>
        <div class="grid grid-cols-2 gap-3">
          <div>
            <label class="field-label" for="xtc-probability">Probability</label>
            <input id="xtc-probability" class="input" type="number" step="0.01" min="0" max="1" bind:value={app.config.xtc_probability} oninput={() => app.scheduleSave()} />
          </div>
          <div>
            <label class="field-label" for="xtc-threshold">Threshold</label>
            <input id="xtc-threshold" class="input" type="number" step="0.01" min="0" max="1" bind:value={app.config.xtc_threshold} oninput={() => app.scheduleSave()} />
          </div>
        </div>
      </div>
      <div>
        <h3 class="group-title">Mirostat</h3>
        <div class="grid grid-cols-3 gap-3">
          <div>
            <label class="field-label" for="mirostat">Mode</label>
            <select id="mirostat" class="select" bind:value={app.config.mirostat} onchange={() => app.scheduleSave()}>
              <option value={0}>disabled</option><option value={1}>1</option><option value={2}>2.0</option>
            </select>
          </div>
          <div>
            <label class="field-label" for="mirostat-lr">LR (eta)</label>
            <input id="mirostat-lr" class="input" type="number" step="0.01" bind:value={app.config.mirostat_lr} oninput={() => app.scheduleSave()} />
          </div>
          <div>
            <label class="field-label" for="mirostat-ent">Ent (tau)</label>
            <input id="mirostat-ent" class="input" type="number" step="0.1" bind:value={app.config.mirostat_ent} oninput={() => app.scheduleSave()} />
          </div>
        </div>
      </div>
      <div>
        <h3 class="group-title">Dynamic temperature</h3>
        <div class="grid grid-cols-2 gap-3">
          <div>
            <label class="field-label" for="dynatemp-range">Range</label>
            <input id="dynatemp-range" class="input" type="number" step="0.05" min="0" bind:value={app.config.dynatemp_range} oninput={() => app.scheduleSave()} />
          </div>
          <div>
            <label class="field-label" for="dynatemp-exp">Exponent</label>
            <input id="dynatemp-exp" class="input" type="number" step="0.05" bind:value={app.config.dynatemp_exp} oninput={() => app.scheduleSave()} />
          </div>
        </div>
      </div>
      <div>
        <h3 class="group-title">Adaptive-p</h3>
        <div class="grid grid-cols-2 gap-3">
          <div>
            <label class="field-label" for="adaptive-target">Target</label>
            <input id="adaptive-target" class="input" type="number" step="0.05" bind:value={app.config.adaptive_target} oninput={() => app.scheduleSave()} />
            <div class="hint">-1 disables it.</div>
          </div>
          <div>
            <label class="field-label" for="adaptive-decay">Decay</label>
            <input id="adaptive-decay" class="input" type="number" step="0.01" min="0" max="0.99" bind:value={app.config.adaptive_decay} oninput={() => app.scheduleSave()} />
          </div>
        </div>
      </div>
    </div>
  </div>

  <div class="adv-group">
    <h3 class="group-title">RoPE and YaRN</h3>
    <div class="grid gap-x-4 gap-y-3.5 sm:grid-cols-2 xl:grid-cols-3">
      <div>
        <label class="field-label" for="rope-scaling">RoPE scaling</label>
        <select id="rope-scaling" class="select" bind:value={app.config.rope_scaling} onchange={() => app.scheduleSave()}>
          <option value="none">none</option>
          <option value="linear">linear</option>
          <option value="yarn">yarn</option>
        </select>
        <div class="hint">Only needed when extending context past the model's native size.</div>
      </div>
      <div>
        <label class="field-label" for="rope-scale">RoPE scale</label>
        <input id="rope-scale" class="input" type="number" step="0.1" min="0" bind:value={app.config.rope_scale} oninput={() => app.scheduleSave()} />
        <div class="hint">0 leaves it unset.</div>
      </div>
      <div>
        <label class="field-label" for="rope-freq-base">RoPE freq base</label>
        <input id="rope-freq-base" class="input" type="number" min="0" bind:value={app.config.rope_freq_base} oninput={() => app.scheduleSave()} />
      </div>
      <div>
        <label class="field-label" for="rope-freq-scale">RoPE freq scale</label>
        <input id="rope-freq-scale" class="input" type="number" step="0.01" min="0" bind:value={app.config.rope_freq_scale} oninput={() => app.scheduleSave()} />
      </div>
      <div>
        <label class="field-label" for="yarn-orig-ctx">YaRN orig context</label>
        <input id="yarn-orig-ctx" class="input" type="number" min="0" bind:value={app.config.yarn_orig_ctx} oninput={() => app.scheduleSave()} />
        <div class="hint">0 uses the model value.</div>
      </div>
      <div>
        <label class="field-label" for="yarn-ext-factor">YaRN ext factor</label>
        <input id="yarn-ext-factor" class="input" type="number" step="0.1" bind:value={app.config.yarn_ext_factor} oninput={() => app.scheduleSave()} />
        <div class="hint">-1 uses the default.</div>
      </div>
      <div>
        <label class="field-label" for="yarn-attn-factor">YaRN attn factor</label>
        <input id="yarn-attn-factor" class="input" type="number" step="0.1" bind:value={app.config.yarn_attn_factor} oninput={() => app.scheduleSave()} />
        <div class="hint">-1 uses the default.</div>
      </div>
      <div>
        <label class="field-label" for="yarn-beta-slow">YaRN beta slow</label>
        <input id="yarn-beta-slow" class="input" type="number" step="0.1" bind:value={app.config.yarn_beta_slow} oninput={() => app.scheduleSave()} />
        <div class="hint">-1 uses the default.</div>
      </div>
      <div>
        <label class="field-label" for="yarn-beta-fast">YaRN beta fast</label>
        <input id="yarn-beta-fast" class="input" type="number" step="0.1" bind:value={app.config.yarn_beta_fast} oninput={() => app.scheduleSave()} />
        <div class="hint">-1 uses the default.</div>
      </div>
    </div>
  </div>

  <div class="adv-group">
    <h3 class="group-title">Extra arguments</h3>
    <div>
      <label class="field-label" for="extra-args">Arguments passed to llama-server</label>
      <input id="extra-args" class="input font-mono !text-[12px]" placeholder="e.g. --log-colors off --no-mmap" bind:value={app.config.extra_args} oninput={() => app.scheduleSave()} />
      <div class="hint">Optional. Split with shell quoting. Use this for any llama-server flag not listed above.</div>
    </div>
  </div>
</section>
