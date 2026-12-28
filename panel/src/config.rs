//! Configuration model, per-model profiles and sampling presets.
use std::fs;
use std::sync::Mutex;

use crate::json::{esc, parse_json, J};
use crate::paths;

#[derive(Clone)]
pub struct Config {
    pub model: String,
    pub mmproj: String,
    pub mmproj_offload: bool,
    pub context_length: i64,
    pub gpu_layers: i64,
    pub flash_attn: String,
    pub kv_unified: bool,
    pub cache_type_k: String,
    pub cache_type_v: String,
    pub threads: i64,
    pub batch_size: i64,
    pub ubatch_size: i64,
    pub parallel: i64,
    pub image_max_tokens: i64,
    pub spec_type: String,
    pub draft_model: String,
    pub draft_ngl: i64,
    pub draft_n_max: i64,
    pub draft_sampling: String,
    pub draft_p_min: f64,
    pub reasoning_effort: String,
    pub reasoning_budget: i64,
    pub sampling_preset: String,
    pub temperature: f64,
    pub top_k: i64,
    pub top_p: f64,
    pub min_p: f64,
    pub repeat_penalty: f64,
    pub extra_args: String,
    pub threads_batch: i64,
    pub kv_offload: bool,
    pub load_mode: String,
    pub act_type: String,
    pub swa_full: bool,
    pub op_offload: bool,
    pub cpu_moe: bool,
    pub n_cpu_moe: i64,
    pub n_cpu_ffn: i64,
    pub moe_cache_mib: i64,
    pub moe_cache_cpu_share: f64,
    pub log_verbosity: i64,
    pub rope_scaling: String,
    pub rope_scale: f64,
    pub rope_freq_base: f64,
    pub rope_freq_scale: f64,
    pub yarn_orig_ctx: i64,
    pub yarn_ext_factor: f64,
    pub yarn_attn_factor: f64,
    pub yarn_beta_slow: f64,
    pub yarn_beta_fast: f64,
    pub spec_draft_n_min: i64,
    pub spec_draft_n_ubatch: i64,
    pub spec_draft_p_split: f64,
    pub seed: i64,
    pub repeat_last_n: i64,
    pub presence_penalty: f64,
    pub frequency_penalty: f64,
    pub typical_p: f64,
    pub top_n_sigma: f64,
    pub dry_multiplier: f64,
    pub dry_base: f64,
    pub dry_allowed_length: i64,
    pub dry_penalty_last_n: i64,
    pub xtc_probability: f64,
    pub xtc_threshold: f64,
    pub mirostat: i64,
    pub mirostat_lr: f64,
    pub mirostat_ent: f64,
    pub dynatemp_range: f64,
    pub dynatemp_exp: f64,
    pub adaptive_target: f64,
    pub adaptive_decay: f64,
    pub ignore_eos: bool,
    pub backend_sampling: bool,
    pub reasoning_preserve: bool,
}

static CONFIG_LOCK: Mutex<()> = Mutex::new(());

impl Config {
    pub fn defaults() -> Config {
        let root = paths::models_default_root();
        let base = paths::base_dir();
        Config {
            model: root.join("AtomicChat/Muse-Glimmer-1.5-30B-Uncensored-GGUF/Muse-Glimmer-1.5-30B-Uncensored-RCO-8700M-IQ2_XXS_RM.gguf").to_string_lossy().to_string(),
            mmproj: root.join("AtomicChat/Muse-Glimmer-1.5-30B-Uncensored-GGUF/mmproj-Muse-Glimmer-1.5-30B-Uncensored-BF16.gguf").to_string_lossy().to_string(),
            mmproj_offload: false,
            context_length: 131072,
            gpu_layers: 99,
            flash_attn: "on".into(),
            kv_unified: true,
            cache_type_k: "f16".into(),
            cache_type_v: "f16".into(),
            threads: 8,
            batch_size: 256,
            ubatch_size: 128,
            parallel: 1,
            image_max_tokens: 1024,
            spec_type: "draft-dflash".into(),
            draft_model: base.join("models/DFlash2-Muse-Glimmer-1.5-30B-LowVRAM-L3.gguf").to_string_lossy().to_string(),
            draft_ngl: 99,
            draft_n_max: 4,
            draft_sampling: "probabilistic".into(),
            draft_p_min: 0.0,
            reasoning_effort: "xhigh".into(),
            reasoning_budget: -1,
            sampling_preset: "Muse XHigh Code".into(),
            temperature: 0.7,
            top_k: 40,
            top_p: 0.95,
            min_p: 0.0,
            repeat_penalty: 1.05,
            extra_args: String::new(),
            threads_batch: 0,
            kv_offload: true,
            load_mode: "auto".into(),
            act_type: "f32".into(),
            swa_full: false,
            op_offload: true,
            cpu_moe: false,
            n_cpu_moe: 0,
            n_cpu_ffn: 0,
            moe_cache_mib: 0,
            moe_cache_cpu_share: 0.0,
            log_verbosity: 3,
            rope_scaling: "none".into(),
            rope_scale: 0.0,
            rope_freq_base: 0.0,
            rope_freq_scale: 0.0,
            yarn_orig_ctx: 0,
            yarn_ext_factor: -1.0,
            yarn_attn_factor: -1.0,
            yarn_beta_slow: -1.0,
            yarn_beta_fast: -1.0,
            spec_draft_n_min: 0,
            spec_draft_n_ubatch: 0,
            spec_draft_p_split: 0.1,
            seed: -1,
            repeat_last_n: 64,
            presence_penalty: 0.0,
            frequency_penalty: 0.0,
            typical_p: 1.0,
            top_n_sigma: -1.0,
            dry_multiplier: 0.0,
            dry_base: 1.75,
            dry_allowed_length: 2,
            dry_penalty_last_n: 64,
            xtc_probability: 0.0,
            xtc_threshold: 0.1,
            mirostat: 0,
            mirostat_lr: 0.1,
            mirostat_ent: 5.0,
            dynatemp_range: 0.0,
            dynatemp_exp: 1.0,
            adaptive_target: -1.0,
            adaptive_decay: 0.9,
            ignore_eos: false,
            backend_sampling: false,
            reasoning_preserve: true,
        }
    }

    pub fn normalize(input: &J) -> Config {
        let d = Config::defaults();
        let obj = match input { J::Obj(_) => input, _ => return d };
        let gs = |k: &str, def: String| obj.get(k).and_then(|v| v.as_str()).map(|s| s.to_string()).unwrap_or(def);
        let gi = |k: &str, def: i64| obj.get(k).and_then(|v| v.as_f64()).map(|n| n.round() as i64).unwrap_or(def);
        let gf = |k: &str, def: f64| obj.get(k).and_then(|v| v.as_f64()).unwrap_or(def);
        let gb = |k: &str, def: bool| obj.get(k).and_then(|v| v.as_bool()).unwrap_or(def);

        let mut cfg = Config {
            model: gs("model", d.model.clone()),
            mmproj: gs("mmproj", d.mmproj.clone()),
            mmproj_offload: gb("mmproj_offload", d.mmproj_offload),
            context_length: gi("context_length", d.context_length),
            gpu_layers: gi("gpu_layers", d.gpu_layers),
            flash_attn: gs("flash_attn", d.flash_attn.clone()),
            kv_unified: gb("kv_unified", d.kv_unified),
            cache_type_k: gs("cache_type_k", d.cache_type_k.clone()),
            cache_type_v: gs("cache_type_v", d.cache_type_v.clone()),
            threads: gi("threads", d.threads),
            batch_size: gi("batch_size", d.batch_size),
            ubatch_size: gi("ubatch_size", d.ubatch_size),
            parallel: gi("parallel", d.parallel),
            image_max_tokens: gi("image_max_tokens", d.image_max_tokens),
            spec_type: gs("spec_type", d.spec_type.clone()),
            draft_model: gs("draft_model", d.draft_model.clone()),
            draft_ngl: gi("draft_ngl", d.draft_ngl),
            draft_n_max: gi("draft_n_max", d.draft_n_max),
            draft_sampling: gs("draft_sampling", d.draft_sampling.clone()),
            draft_p_min: gf("draft_p_min", d.draft_p_min),
            reasoning_effort: gs("reasoning_effort", d.reasoning_effort.clone()),
            reasoning_budget: gi("reasoning_budget", d.reasoning_budget),
            sampling_preset: gs("sampling_preset", d.sampling_preset.clone()),
            temperature: gf("temperature", d.temperature),
            top_k: gi("top_k", d.top_k),
            top_p: gf("top_p", d.top_p),
            min_p: gf("min_p", d.min_p),
            repeat_penalty: gf("repeat_penalty", d.repeat_penalty),
            extra_args: gs("extra_args", d.extra_args.clone()),
            threads_batch: gi("threads_batch", d.threads_batch),
            kv_offload: gb("kv_offload", d.kv_offload),
            load_mode: gs("load_mode", d.load_mode.clone()),
            act_type: gs("act_type", d.act_type.clone()),
            swa_full: gb("swa_full", d.swa_full),
            op_offload: gb("op_offload", d.op_offload),
            cpu_moe: gb("cpu_moe", d.cpu_moe),
            n_cpu_moe: gi("n_cpu_moe", d.n_cpu_moe),
            n_cpu_ffn: gi("n_cpu_ffn", d.n_cpu_ffn),
            moe_cache_mib: gi("moe_cache_mib", d.moe_cache_mib),
            moe_cache_cpu_share: gf("moe_cache_cpu_share", d.moe_cache_cpu_share),
            log_verbosity: gi("log_verbosity", d.log_verbosity),
            rope_scaling: gs("rope_scaling", d.rope_scaling.clone()),
            rope_scale: gf("rope_scale", d.rope_scale),
            rope_freq_base: gf("rope_freq_base", d.rope_freq_base),
            rope_freq_scale: gf("rope_freq_scale", d.rope_freq_scale),
            yarn_orig_ctx: gi("yarn_orig_ctx", d.yarn_orig_ctx),
            yarn_ext_factor: gf("yarn_ext_factor", d.yarn_ext_factor),
            yarn_attn_factor: gf("yarn_attn_factor", d.yarn_attn_factor),
            yarn_beta_slow: gf("yarn_beta_slow", d.yarn_beta_slow),
            yarn_beta_fast: gf("yarn_beta_fast", d.yarn_beta_fast),
            spec_draft_n_min: gi("spec_draft_n_min", d.spec_draft_n_min),
            spec_draft_n_ubatch: gi("spec_draft_n_ubatch", d.spec_draft_n_ubatch),
            spec_draft_p_split: gf("spec_draft_p_split", d.spec_draft_p_split),
            seed: gi("seed", d.seed),
            repeat_last_n: gi("repeat_last_n", d.repeat_last_n),
            presence_penalty: gf("presence_penalty", d.presence_penalty),
            frequency_penalty: gf("frequency_penalty", d.frequency_penalty),
            typical_p: gf("typical_p", d.typical_p),
            top_n_sigma: gf("top_n_sigma", d.top_n_sigma),
            dry_multiplier: gf("dry_multiplier", d.dry_multiplier),
            dry_base: gf("dry_base", d.dry_base),
            dry_allowed_length: gi("dry_allowed_length", d.dry_allowed_length),
            dry_penalty_last_n: gi("dry_penalty_last_n", d.dry_penalty_last_n),
            xtc_probability: gf("xtc_probability", d.xtc_probability),
            xtc_threshold: gf("xtc_threshold", d.xtc_threshold),
            mirostat: gi("mirostat", d.mirostat),
            mirostat_lr: gf("mirostat_lr", d.mirostat_lr),
            mirostat_ent: gf("mirostat_ent", d.mirostat_ent),
            dynatemp_range: gf("dynatemp_range", d.dynatemp_range),
            dynatemp_exp: gf("dynatemp_exp", d.dynatemp_exp),
            adaptive_target: gf("adaptive_target", d.adaptive_target),
            adaptive_decay: gf("adaptive_decay", d.adaptive_decay),
            ignore_eos: gb("ignore_eos", d.ignore_eos),
            backend_sampling: gb("backend_sampling", d.backend_sampling),
            reasoning_preserve: gb("reasoning_preserve", d.reasoning_preserve),
        };
        if !matches!(cfg.flash_attn.as_str(), "auto" | "on" | "off") { cfg.flash_attn = "on".into(); }
        if !matches!(cfg.draft_sampling.as_str(), "probabilistic" | "greedy") { cfg.draft_sampling = "probabilistic".into(); }
        if !matches!(cfg.spec_type.as_str(), "none" | "draft-dflash" | "draft-dflash2") { cfg.spec_type = "draft-dflash".into(); }
        if !matches!(cfg.reasoning_effort.as_str(), "low" | "medium" | "high" | "xhigh" | "") { cfg.reasoning_effort = "xhigh".into(); }
        if !matches!(cfg.load_mode.as_str(), "auto" | "none" | "mmap" | "mlock" | "mmap+mlock" | "dio") { cfg.load_mode = "auto".into(); }
        if !matches!(cfg.act_type.as_str(), "f32" | "bf16") { cfg.act_type = "f32".into(); }
        if !matches!(cfg.rope_scaling.as_str(), "none" | "linear" | "yarn") { cfg.rope_scaling = "none".into(); }
        if !(0..=5).contains(&cfg.log_verbosity) { cfg.log_verbosity = 3; }
        if !(0..=2).contains(&cfg.mirostat) { cfg.mirostat = 0; }
        cfg
    }

    pub fn from_body(body: &J) -> Config {
        let target = body.get("config").unwrap_or(body);
        Config::normalize(target)
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"model\":{},\"mmproj\":{},\"mmproj_offload\":{},\"context_length\":{},\"gpu_layers\":{},\"flash_attn\":{},\"kv_unified\":{},\"cache_type_k\":{},\"cache_type_v\":{},\"threads\":{},\"batch_size\":{},\"ubatch_size\":{},\"parallel\":{},\"image_max_tokens\":{},\"spec_type\":{},\"draft_model\":{},\"draft_ngl\":{},\"draft_n_max\":{},\"draft_sampling\":{},\"draft_p_min\":{},\"reasoning_effort\":{},\"reasoning_budget\":{},\"sampling_preset\":{},\"temperature\":{},\"top_k\":{},\"top_p\":{},\"min_p\":{},\"repeat_penalty\":{},\"extra_args\":{},\"threads_batch\":{},\"kv_offload\":{},\"load_mode\":{},\"act_type\":{},\"swa_full\":{},\"op_offload\":{},\"cpu_moe\":{},\"n_cpu_moe\":{},\"n_cpu_ffn\":{},\"moe_cache_mib\":{},\"moe_cache_cpu_share\":{},\"log_verbosity\":{},\"rope_scaling\":{},\"rope_scale\":{},\"rope_freq_base\":{},\"rope_freq_scale\":{},\"yarn_orig_ctx\":{},\"yarn_ext_factor\":{},\"yarn_attn_factor\":{},\"yarn_beta_slow\":{},\"yarn_beta_fast\":{},\"spec_draft_n_min\":{},\"spec_draft_n_ubatch\":{},\"spec_draft_p_split\":{},\"seed\":{},\"repeat_last_n\":{},\"presence_penalty\":{},\"frequency_penalty\":{},\"typical_p\":{},\"top_n_sigma\":{},\"dry_multiplier\":{},\"dry_base\":{},\"dry_allowed_length\":{},\"dry_penalty_last_n\":{},\"xtc_probability\":{},\"xtc_threshold\":{},\"mirostat\":{},\"mirostat_lr\":{},\"mirostat_ent\":{},\"dynatemp_range\":{},\"dynatemp_exp\":{},\"adaptive_target\":{},\"adaptive_decay\":{},\"ignore_eos\":{},\"backend_sampling\":{},\"reasoning_preserve\":{}}}",
            esc(&self.model), esc(&self.mmproj), self.mmproj_offload, self.context_length, self.gpu_layers,
            esc(&self.flash_attn), self.kv_unified, esc(&self.cache_type_k), esc(&self.cache_type_v),
            self.threads, self.batch_size, self.ubatch_size, self.parallel, self.image_max_tokens,
            esc(&self.spec_type), esc(&self.draft_model), self.draft_ngl, self.draft_n_max,
            esc(&self.draft_sampling), self.draft_p_min, esc(&self.reasoning_effort), self.reasoning_budget,
            esc(&self.sampling_preset), self.temperature, self.top_k, self.top_p, self.min_p,
            self.repeat_penalty, esc(&self.extra_args),
            self.threads_batch, self.kv_offload, esc(&self.load_mode), esc(&self.act_type), self.swa_full,
            self.op_offload, self.cpu_moe, self.n_cpu_moe, self.n_cpu_ffn, self.moe_cache_mib,
            self.moe_cache_cpu_share, self.log_verbosity, esc(&self.rope_scaling), self.rope_scale,
            self.rope_freq_base, self.rope_freq_scale, self.yarn_orig_ctx, self.yarn_ext_factor,
            self.yarn_attn_factor, self.yarn_beta_slow, self.yarn_beta_fast, self.spec_draft_n_min,
            self.spec_draft_n_ubatch, self.spec_draft_p_split, self.seed, self.repeat_last_n,
            self.presence_penalty, self.frequency_penalty, self.typical_p, self.top_n_sigma,
            self.dry_multiplier, self.dry_base, self.dry_allowed_length, self.dry_penalty_last_n,
            self.xtc_probability, self.xtc_threshold, self.mirostat, self.mirostat_lr, self.mirostat_ent,
            self.dynatemp_range, self.dynatemp_exp, self.adaptive_target, self.adaptive_decay,
            self.ignore_eos, self.backend_sampling, self.reasoning_preserve,
        )
    }
}

pub fn load_config() -> Config {
    if let Ok(text) = fs::read_to_string(paths::config_file()) {
        if let Some(j) = parse_json(&text) {
            return Config::normalize(&j);
        }
    }
    Config::defaults()
}

fn load_profiles_inner() -> Vec<(String, Config)> {
    let mut out: Vec<(String, Config)> = Vec::new();
    if let Ok(text) = fs::read_to_string(paths::profiles_file()) {
        if let Some(J::Obj(items)) = parse_json(&text) {
            for (k, v) in items {
                out.push((k, Config::normalize(&v)));
            }
        }
    }
    out
}

fn write_profiles(items: &[(String, Config)]) {
    let _ = fs::create_dir_all(paths::panel_dir());
    let body = format!(
        "{{{}}}",
        items.iter().map(|(k, v)| format!("{}:{}", esc(k), v.to_json())).collect::<Vec<_>>().join(",")
    );
    let _ = fs::write(paths::profiles_file(), body);
}

/// Save active config and remember it as the profile for its model.
pub fn save_config(cfg: &Config) -> Config {
    let _guard = CONFIG_LOCK.lock();
    let _ = fs::create_dir_all(paths::panel_dir());
    let cfg = Config::normalize(&parse_json(&cfg.to_json()).unwrap_or(J::Null));
    let _ = fs::write(paths::config_file(), cfg.to_json());
    if !cfg.model.is_empty() {
        let mut profiles = load_profiles_inner();
        if let Some(item) = profiles.iter_mut().find(|(k, _)| k == &cfg.model) {
            item.1 = cfg.clone();
        } else {
            profiles.push((cfg.model.clone(), cfg.clone()));
        }
        write_profiles(&profiles);
    }
    cfg
}

/// Seed profiles file from the active config on startup.
pub fn seed_profiles() {
    let _guard = CONFIG_LOCK.lock();
    if paths::profiles_file().exists() { return; }
    let cfg = load_config();
    if !cfg.model.is_empty() {
        write_profiles(&[(cfg.model.clone(), cfg)]);
    }
}

pub fn profiles_json() -> String {
    let profiles = load_profiles_inner();
    format!(
        "{{{}}}",
        profiles.iter().map(|(k, v)| format!("{}:{}", esc(k), v.to_json())).collect::<Vec<_>>().join(",")
    )
}

/// Replace the saved profile map after normalizing every config.
pub fn replace_profiles(items: Vec<(String, Config)>) -> Result<usize, String> {
    let _guard = CONFIG_LOCK.lock();
    let mut clean: Vec<(String, Config)> = Vec::new();
    for (k, v) in items {
        let key = k.trim().to_string();
        if key.is_empty() { continue; }
        let parsed = parse_json(&v.to_json()).unwrap_or(J::Null);
        let mut cfg = Config::normalize(&parsed);
        cfg.model = key.clone();
        if let Some(existing) = clean.iter_mut().find(|(ek, _)| ek == &key) {
            existing.1 = cfg;
        } else {
            clean.push((key, cfg));
        }
    }
    write_profiles(&clean);
    Ok(clean.len())
}

/// Reset saved profiles to the single active model config.
pub fn reset_profiles() -> usize {
    let _guard = CONFIG_LOCK.lock();
    let cfg = load_config();
    if cfg.model.is_empty() {
        write_profiles(&[]);
        0
    } else {
        write_profiles(&[(cfg.model.clone(), cfg)]);
        1
    }
}

// ---------------------------------------------------------------- presets

#[derive(Clone)]
pub struct Preset {
    pub name: String,
    pub temperature: f64,
    pub top_p: f64,
    pub top_k: i64,
    pub min_p: f64,
    pub repeat_penalty: f64,
}

impl Preset {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"name\":{},\"temperature\":{},\"top_p\":{},\"top_k\":{},\"min_p\":{},\"repeat_penalty\":{}}}",
            esc(&self.name), self.temperature, self.top_p, self.top_k, self.min_p, self.repeat_penalty
        )
    }
}

pub fn default_presets() -> Vec<Preset> {
    vec![
        Preset { name: "Muse XHigh Code".into(), temperature: 0.7, top_p: 0.95, top_k: 40, min_p: 0.0, repeat_penalty: 1.05 },
        Preset { name: "Muse IQ3 XXS".into(), temperature: 1.0, top_p: 0.95, top_k: 64, min_p: 0.0, repeat_penalty: 1.0 },
        Preset { name: "Ink2".into(), temperature: 1.0, top_p: 1.0, top_k: 0, min_p: 0.0, repeat_penalty: 1.1 },
    ]
}

fn write_presets(items: &[Preset]) {
    let _ = fs::create_dir_all(paths::panel_dir());
    let body = format!(
        "[{}]",
        items.iter().map(|p| p.to_json()).collect::<Vec<_>>().join(",")
    );
    let _ = fs::write(paths::presets_file(), body);
}

pub fn load_presets() -> Vec<Preset> {
    if let Ok(text) = fs::read_to_string(paths::presets_file()) {
        if let Some(J::Arr(arr)) = parse_json(&text) {
            let mut out = Vec::new();
            for item in arr {
                let name = item.get("name").and_then(|v| v.as_str()).unwrap_or_default().trim().to_string();
                if name.is_empty() || name == "__custom__" { continue; }
                out.push(Preset {
                    name,
                    temperature: item.get("temperature").and_then(|v| v.as_f64()).unwrap_or(0.7),
                    top_p: item.get("top_p").and_then(|v| v.as_f64()).unwrap_or(0.95),
                    top_k: item.get("top_k").and_then(|v| v.as_f64()).map(|n| n.round() as i64).unwrap_or(40),
                    min_p: item.get("min_p").and_then(|v| v.as_f64()).unwrap_or(0.0),
                    repeat_penalty: item.get("repeat_penalty").and_then(|v| v.as_f64()).unwrap_or(1.05),
                });
            }
            if !out.is_empty() { return out; }
        }
    }
    let defaults = default_presets();
    write_presets(&defaults);
    defaults
}

pub fn presets_json() -> String {
    let items = load_presets();
    format!("[{}]", items.iter().map(|p| p.to_json()).collect::<Vec<_>>().join(","))
}

pub fn save_preset(name: &str, temperature: f64, top_p: f64, top_k: i64, min_p: f64, repeat_penalty: f64) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() || name.len() > 60 { return Err("Preset name must be 1-60 characters".into()); }
    if name == "__custom__" { return Err("The name '__custom__' is reserved".into()); }
    let mut items = load_presets();
    let preset = Preset { name: name.to_string(), temperature, top_p, top_k, min_p, repeat_penalty };
    if let Some(existing) = items.iter_mut().find(|p| p.name == name) {
        *existing = preset;
    } else {
        items.push(preset);
    }
    write_presets(&items);
    Ok(())
}

pub fn delete_preset(name: &str) -> Result<(), String> {
    let name = name.trim();
    let mut items = load_presets();
    let before = items.len();
    items.retain(|p| p.name != name);
    if items.len() == before { return Err("Preset not found".into()); }
    write_presets(&items);
    Ok(())
}

/// Replace the whole sampling preset file. Duplicate names keep the last one.
pub fn replace_presets(items: Vec<Preset>) -> Result<usize, String> {
    let mut clean: Vec<Preset> = Vec::new();
    for p in items {
        let name = p.name.trim().to_string();
        if name.is_empty() || name.len() > 60 { return Err("Preset name must be 1-60 characters".into()); }
        if name == "__custom__" { return Err("The name '__custom__' is reserved".into()); }
        let preset = Preset {
            name: name.clone(),
            temperature: p.temperature,
            top_p: p.top_p,
            top_k: p.top_k,
            min_p: p.min_p,
            repeat_penalty: p.repeat_penalty,
        };
        if let Some(existing) = clean.iter_mut().find(|x| x.name == name) {
            *existing = preset;
        } else {
            clean.push(preset);
        }
    }
    let count = clean.len();
    write_presets(&clean);
    Ok(count)
}

/// Restore the built-in sampling presets.
pub fn reset_presets() -> usize {
    let items = default_presets();
    let count = items.len();
    write_presets(&items);
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_normalize() {
        let c = Config::defaults();
        let c2 = Config::normalize(&parse_json(&c.to_json()).unwrap());
        assert_eq!(c2.model, c.model);
        assert_eq!(c2.temperature, c.temperature);
        assert_eq!(c2.kv_unified, c.kv_unified);
        assert_eq!(c2.log_verbosity, 3);
    }
}
