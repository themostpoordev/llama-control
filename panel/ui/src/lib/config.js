export const BASE_CONFIG = {
  model: '', mmproj: '', mmproj_offload: false, context_length: 131072, gpu_layers: 99,
  flash_attn: 'on', kv_unified: true, cache_type_k: 'f16', cache_type_v: 'f16',
  threads: 8, batch_size: 256, ubatch_size: 128, parallel: 1, image_max_tokens: 1024,
  spec_type: 'draft-dflash', draft_model: '', draft_ngl: 99, draft_n_max: 4,
  draft_sampling: 'probabilistic', draft_p_min: 0, reasoning_effort: 'xhigh',
  reasoning_budget: -1, sampling_preset: 'Muse XHigh Code', temperature: 0.7,
  top_k: 40, top_p: 0.95, min_p: 0, repeat_penalty: 1.05, extra_args: '',
  threads_batch: 0, kv_offload: true, load_mode: 'auto', act_type: 'f32', swa_full: false,
  op_offload: true, cpu_moe: false, n_cpu_moe: 0, n_cpu_ffn: 0, moe_cache_mib: 0,
  moe_cache_cpu_share: 0, log_verbosity: 3,
  rope_scaling: 'none', rope_scale: 0, rope_freq_base: 0, rope_freq_scale: 0,
  yarn_orig_ctx: 0, yarn_ext_factor: -1, yarn_attn_factor: -1, yarn_beta_slow: -1, yarn_beta_fast: -1,
  spec_draft_n_min: 0, spec_draft_n_ubatch: 0, spec_draft_p_split: 0.1,
  seed: -1, repeat_last_n: 64, presence_penalty: 0, frequency_penalty: 0, typical_p: 1,
  top_n_sigma: -1, dry_multiplier: 0, dry_base: 1.75, dry_allowed_length: 2,
  dry_penalty_last_n: 64, xtc_probability: 0, xtc_threshold: 0.1,
  mirostat: 0, mirostat_lr: 0.1, mirostat_ent: 5, dynatemp_range: 0, dynatemp_exp: 1,
  adaptive_target: -1, adaptive_decay: 0.9, ignore_eos: false, backend_sampling: false,
  reasoning_preserve: true,
}

export function normalizeClient(cfg) {
  return Object.assign({}, BASE_CONFIG, cfg || {})
}

/** Default config for a model the user has never configured before. */
export function defaultConfigForModel(model) {
  const mmproj = (model?.mmprojs && model.mmprojs[0]) || ''
  const draft = model?.suggested_draft || ''
  return normalizeClient({
    model: model?.path || '',
    mmproj,
    mmproj_offload: false,
    spec_type: draft ? 'draft-dflash' : 'none',
    draft_model: draft,
  })
}
