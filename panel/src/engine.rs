//! llama-server process supervision, command building, status and hardware info.
use std::env;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::config::Config;
use crate::json::{esc, J};
use crate::paths;

static ENGINE_CHILD: Mutex<Option<Child>> = Mutex::new(None);
static HW_CACHE: Mutex<Option<(Instant, String)>> = Mutex::new(None);
static LOCAL_COMMIT: Mutex<Option<(u64, u64, Option<String>)>> = Mutex::new(None);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn now_secs() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

fn shlex_split(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\'' && !in_double { in_single = !in_single; continue; }
        if c == '"' && !in_single { in_double = !in_double; continue; }
        if c == '\\' && !in_single {
            if let Some(n) = chars.next() { cur.push(n); }
            continue;
        }
        if c.is_whitespace() && !in_single && !in_double {
            if !cur.is_empty() { out.push(std::mem::take(&mut cur)); }
            continue;
        }
        cur.push(c);
    }
    if !cur.is_empty() { out.push(cur); }
    out
}

pub fn build_command(cfg: &Config) -> Vec<String> {
    let mut c: Vec<String> = vec![paths::server_bin().to_string_lossy().to_string(), "--model".into(), cfg.model.clone()];
    if !cfg.mmproj.is_empty() {
        c.extend(["--mmproj".into(), cfg.mmproj.clone()]);
        if cfg.mmproj_offload { c.push("--mmproj-offload".into()); } else { c.push("--no-mmproj-offload".into()); }
    }
    c.extend([
        "--gpu-layers".into(), cfg.gpu_layers.to_string(),
        "--ctx-size".into(), cfg.context_length.to_string(),
        "--flash-attn".into(), cfg.flash_attn.clone(),
    ]);
    if cfg.kv_unified { c.push("--kv-unified".into()); }
    c.extend([
        "--cache-type-k".into(), cfg.cache_type_k.clone(),
        "--cache-type-v".into(), cfg.cache_type_v.clone(),
        "--threads".into(), cfg.threads.to_string(),
        "--batch-size".into(), cfg.batch_size.to_string(),
        "--ubatch-size".into(), cfg.ubatch_size.to_string(),
        "--parallel".into(), cfg.parallel.to_string(),
    ]);
    if cfg.image_max_tokens > 0 { c.extend(["--image-max-tokens".into(), cfg.image_max_tokens.to_string()]); }
    if cfg.spec_type != "none" && !cfg.draft_model.is_empty() {
        c.extend([
            "--spec-type".into(), cfg.spec_type.clone(),
            "--spec-draft-model".into(), cfg.draft_model.clone(),
            "--spec-draft-ngl".into(), cfg.draft_ngl.to_string(),
            "--spec-draft-n-max".into(), cfg.draft_n_max.to_string(),
            "--spec-draft-sampling".into(), cfg.draft_sampling.clone(),
            "--spec-draft-p-min".into(), cfg.draft_p_min.to_string(),
        ]);
        if cfg.spec_draft_n_min > 0 { c.extend(["--spec-draft-n-min".into(), cfg.spec_draft_n_min.to_string()]); }
        if cfg.spec_draft_n_ubatch > 0 { c.extend(["--spec-draft-n-ubatch".into(), cfg.spec_draft_n_ubatch.to_string()]); }
        if (cfg.spec_draft_p_split - 0.1).abs() > 1e-9 { c.extend(["--spec-draft-p-split".into(), cfg.spec_draft_p_split.to_string()]); }
    }
    if !cfg.reasoning_effort.is_empty() {
        c.extend(["--chat-template-kwargs".into(), format!("{{\"reasoning_effort\":\"{}\"}}", cfg.reasoning_effort)]);
    }
    c.extend(["--reasoning-budget".into(), cfg.reasoning_budget.to_string()]);
    c.extend([
        "--temp".into(), cfg.temperature.to_string(),
        "--top-k".into(), cfg.top_k.to_string(),
        "--top-p".into(), cfg.top_p.to_string(),
        "--min-p".into(), cfg.min_p.to_string(),
        "--repeat-penalty".into(), cfg.repeat_penalty.to_string(),
    ]);
    if cfg.threads_batch > 0 { c.extend(["--threads-batch".into(), cfg.threads_batch.to_string()]); }
    if !cfg.kv_offload { c.push("--no-kv-offload".into()); }
    if cfg.load_mode != "auto" { c.extend(["--load-mode".into(), cfg.load_mode.clone()]); }
    if cfg.act_type != "f32" { c.extend(["--act-type".into(), cfg.act_type.clone()]); }
    if cfg.swa_full { c.push("--swa-full".into()); }
    if !cfg.op_offload { c.push("--no-op-offload".into()); }
    if cfg.cpu_moe { c.push("--cpu-moe".into()); }
    if cfg.n_cpu_moe > 0 { c.extend(["--n-cpu-moe".into(), cfg.n_cpu_moe.to_string()]); }
    if cfg.n_cpu_ffn > 0 { c.extend(["--n-cpu-ffn".into(), cfg.n_cpu_ffn.to_string()]); }
    if cfg.moe_cache_mib > 0 { c.extend(["--moe-cache-mib".into(), cfg.moe_cache_mib.to_string()]); }
    if cfg.moe_cache_cpu_share > 0.0 { c.extend(["--moe-cache-cpu-share".into(), cfg.moe_cache_cpu_share.to_string()]); }
    if cfg.log_verbosity != 3 { c.extend(["--log-verbosity".into(), cfg.log_verbosity.to_string()]); }
    if !cfg.reasoning_preserve { c.push("--no-reasoning-preserve".into()); }
    if cfg.rope_scaling != "none" { c.extend(["--rope-scaling".into(), cfg.rope_scaling.clone()]); }
    if cfg.rope_scale > 0.0 { c.extend(["--rope-scale".into(), cfg.rope_scale.to_string()]); }
    if cfg.rope_freq_base > 0.0 { c.extend(["--rope-freq-base".into(), cfg.rope_freq_base.to_string()]); }
    if cfg.rope_freq_scale > 0.0 { c.extend(["--rope-freq-scale".into(), cfg.rope_freq_scale.to_string()]); }
    if cfg.yarn_orig_ctx > 0 { c.extend(["--yarn-orig-ctx".into(), cfg.yarn_orig_ctx.to_string()]); }
    if (cfg.yarn_ext_factor + 1.0).abs() > 1e-9 { c.extend(["--yarn-ext-factor".into(), cfg.yarn_ext_factor.to_string()]); }
    if (cfg.yarn_attn_factor + 1.0).abs() > 1e-9 { c.extend(["--yarn-attn-factor".into(), cfg.yarn_attn_factor.to_string()]); }
    if (cfg.yarn_beta_slow + 1.0).abs() > 1e-9 { c.extend(["--yarn-beta-slow".into(), cfg.yarn_beta_slow.to_string()]); }
    if (cfg.yarn_beta_fast + 1.0).abs() > 1e-9 { c.extend(["--yarn-beta-fast".into(), cfg.yarn_beta_fast.to_string()]); }
    if cfg.seed != -1 { c.extend(["--seed".into(), cfg.seed.to_string()]); }
    if cfg.repeat_last_n != 64 { c.extend(["--repeat-last-n".into(), cfg.repeat_last_n.to_string()]); }
    if cfg.presence_penalty > 0.0 { c.extend(["--presence-penalty".into(), cfg.presence_penalty.to_string()]); }
    if cfg.frequency_penalty > 0.0 { c.extend(["--frequency-penalty".into(), cfg.frequency_penalty.to_string()]); }
    if (cfg.typical_p - 1.0).abs() > 1e-9 { c.extend(["--typical".into(), cfg.typical_p.to_string()]); }
    if (cfg.top_n_sigma + 1.0).abs() > 1e-9 { c.extend(["--top-n-sigma".into(), cfg.top_n_sigma.to_string()]); }
    if cfg.dry_multiplier > 0.0 {
        c.extend([
            "--dry-multiplier".into(), cfg.dry_multiplier.to_string(),
            "--dry-base".into(), cfg.dry_base.to_string(),
            "--dry-allowed-length".into(), cfg.dry_allowed_length.to_string(),
            "--dry-penalty-last-n".into(), cfg.dry_penalty_last_n.to_string(),
        ]);
    }
    if cfg.xtc_probability > 0.0 {
        c.extend(["--xtc-probability".into(), cfg.xtc_probability.to_string(), "--xtc-threshold".into(), cfg.xtc_threshold.to_string()]);
    }
    if cfg.mirostat > 0 {
        c.extend([
            "--mirostat".into(), cfg.mirostat.to_string(),
            "--mirostat-lr".into(), cfg.mirostat_lr.to_string(),
            "--mirostat-ent".into(), cfg.mirostat_ent.to_string(),
        ]);
    }
    if cfg.dynatemp_range > 0.0 {
        c.extend(["--dynatemp-range".into(), cfg.dynatemp_range.to_string(), "--dynatemp-exp".into(), cfg.dynatemp_exp.to_string()]);
    }
    if cfg.adaptive_target >= 0.0 {
        c.extend(["--adaptive-target".into(), cfg.adaptive_target.to_string(), "--adaptive-decay".into(), cfg.adaptive_decay.to_string()]);
    }
    if cfg.ignore_eos { c.push("--ignore-eos".into()); }
    if cfg.backend_sampling { c.push("--backend-sampling".into()); }
    let extra = cfg.extra_args.trim();
    if !extra.is_empty() { c.extend(shlex_split(extra)); }
    c.extend(["--host".into(), paths::ENGINE_HOST.into(), "--port".into(), paths::ENGINE_PORT.to_string()]);
    c
}

fn proc_cmdline(pid: u32) -> String {
    match fs::read(format!("/proc/{}/cmdline", pid)) {
        Ok(mut b) => {
            for x in b.iter_mut() { if *x == 0 { *x = b' '; } }
            String::from_utf8_lossy(&b).to_string()
        }
        Err(_) => String::new(),
    }
}

pub fn pid_alive(pid: u32) -> bool {
    Path::new(&format!("/proc/{}", pid)).exists()
}

pub fn read_pid_file(path: &Path) -> Option<u32> {
    fs::read_to_string(path).ok()?.trim().parse::<u32>().ok()
}

pub fn proc_cmdline_pub(pid: u32) -> String { proc_cmdline(pid) }

fn proc_exe_matches(pid: u32, expected: &Path) -> bool {
    fs::read_link(format!("/proc/{}/exe", pid))
        .map(|p| p == expected)
        .unwrap_or(false)
}

fn find_engine_pids(scan_all: bool) -> Vec<u32> {
    let bin = fs::canonicalize(paths::server_bin()).unwrap_or_else(|_| paths::server_bin());
    let mut pids: Vec<u32> = Vec::new();
    if let Some(p) = read_pid_file(&paths::pid_file()) {
        if pid_alive(p) && proc_exe_matches(p, &bin) { pids.push(p); }
    }
    // Fallback scan only when needed (server started outside the panel: HTTP is up).
    if pids.is_empty() && scan_all {
        if let Ok(rd) = fs::read_dir("/proc") {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if let Ok(pid) = name.parse::<u32>() {
                    if pids.contains(&pid) || pid == std::process::id() { continue; }
                    if proc_exe_matches(pid, &bin) { pids.push(pid); }
                }
            }
        }
    }
    pids.sort();
    pids
}

pub fn engine_http_ok() -> bool {
    let addr = format!("{}:{}", paths::ENGINE_HOST, paths::ENGINE_PORT);
    let sock = match addr.parse() { Ok(a) => a, Err(_) => return false };
    if let Ok(mut st) = TcpStream::connect_timeout(&sock, Duration::from_millis(150)) {
        let _ = st.set_read_timeout(Some(Duration::from_millis(250)));
        let _ = st.set_write_timeout(Some(Duration::from_millis(100)));
        let req = "GET /v1/models HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n";
        if st.write_all(req.as_bytes()).is_ok() {
            let mut buf = [0u8; 128];
            if let Ok(n) = st.read(&mut buf) {
                let s = String::from_utf8_lossy(&buf[..n]);
                return s.starts_with("HTTP/1.") && s.contains(" 200");
            }
        }
    }
    false
}

fn reap_child() {
    if let Ok(mut g) = ENGINE_CHILD.lock() {
        if let Some(child) = g.as_mut() {
            if let Ok(Some(_)) = child.try_wait() { *g = None; }
        }
    }
}

pub fn stop_engine() -> Vec<u32> {
    let pids = find_engine_pids(true);
    if pids.is_empty() {
        let _ = fs::remove_file(paths::pid_file());
        reap_child();
        if let Ok(mut g) = ENGINE_CHILD.lock() {
            if let Some(mut c) = g.take() { let _ = c.wait(); }
        }
        return pids;
    }
    for p in &pids { let _ = Command::new("kill").arg("-TERM").arg(p.to_string()).status(); }
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        reap_child();
        if !pids.iter().any(|p| pid_alive(*p)) { break; }
        thread::sleep(Duration::from_millis(150));
    }
    for p in &pids {
        if pid_alive(*p) { let _ = Command::new("kill").arg("-9").arg(p.to_string()).status(); }
    }
    thread::sleep(Duration::from_millis(250));
    reap_child();
    if let Ok(mut g) = ENGINE_CHILD.lock() {
        if let Some(mut c) = g.take() { let _ = c.try_wait(); let _ = c.kill(); let _ = c.wait(); }
    }
    let _ = fs::remove_file(paths::pid_file());
    pids
}

pub fn engine_status_json() -> String {
    reap_child();
    let http_ok = engine_http_ok();
    let pids = find_engine_pids(http_ok);
    let status = if http_ok { "running" } else if !pids.is_empty() { "starting" } else { "stopped" };
    if pids.is_empty() { let _ = fs::remove_file(paths::pid_file()); }
    let active = if !pids.is_empty() {
        fs::read_to_string(paths::active_file()).unwrap_or_else(|_| "null".into())
    } else { "null".into() };
    let pid_json = pids.first().map(|p| p.to_string()).unwrap_or_else(|| "null".into());
    let pids_json = format!("[{}]", pids.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(","));
    format!(
        "{{\"status\":\"{}\",\"pid\":{},\"pids\":{},\"port\":{},\"http_ok\":{},\"active\":{}}}",
        status, pid_json, pids_json, paths::ENGINE_PORT, http_ok, active
    )
}

pub fn start_engine(body: &J) -> Result<String, String> {
    let cfg = Config::from_body(body);
    let _ = fs::create_dir_all(paths::logs_dir());
    let cfg = crate::config::save_config(&cfg)?;
    if !Path::new(&cfg.model).is_file() { return Err(format!("Model file not found: {}", cfg.model)); }
    if !cfg.mmproj.is_empty() && !Path::new(&cfg.mmproj).is_file() { return Err(format!("mmproj file not found: {}", cfg.mmproj)); }
    if cfg.spec_type != "none" && !cfg.draft_model.is_empty() && !Path::new(&cfg.draft_model).is_file() {
        return Err(format!("Draft model file not found: {}", cfg.draft_model));
    }
    if !paths::server_bin().is_file() { return Err(format!("Engine binary not found: {}", paths::server_bin().display())); }

    stop_engine();
    let cmd = build_command(&cfg);
    let runtime = paths::runtime_dir().to_string_lossy().to_string();
    let env_ld = match env::var("LD_LIBRARY_PATH") {
        Ok(v) if !v.is_empty() => format!("{}:{}", runtime, v),
        _ => runtime,
    };
    let logf = OpenOptions::new().create(true).write(true).truncate(true).open(paths::server_log())
        .map_err(|e| format!("Cannot open server.log: {}", e))?;
    let logf2 = logf.try_clone().map_err(|e| e.to_string())?;
    let child = Command::new(&cmd[0])
        .args(&cmd[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::from(logf))
        .stderr(Stdio::from(logf2))
        .current_dir(paths::base_dir())
        .env("LD_LIBRARY_PATH", env_ld)
        .env("GGML_CUDA_ENABLE_UNIFIED_MEMORY", "1")
        .spawn()
        .map_err(|e| format!("Failed to start llama-server: {}", e))?;
    let pid = child.id();
    let _ = fs::write(paths::pid_file(), pid.to_string());
    let cmd_json = format!("[{}]", cmd.iter().map(|a| esc(a)).collect::<Vec<_>>().join(","));
    let active = format!(
        "{{\"config\":{},\"command\":{},\"started_at\":{}}}",
        cfg.to_json(), cmd_json, now_secs()
    );
    let _ = fs::write(paths::active_file(), active);
    if let Ok(mut g) = ENGINE_CHILD.lock() {
        if let Some(mut old) = g.replace(child) { let _ = old.try_wait(); }
    }
    Ok(format!("{{\"ok\":true,\"pid\":{},\"command\":{}}}", pid, cmd_json))
}

const DEFAULT_ENGINE_TOOLS: [&str; 9] = [
    "llama-server", "llama-cli", "llama-bench", "llama-tokenize", "llama-imatrix",
    "llama-quantize", "llama-perplexity", "llama-export-lora", "llama-gguf-split",
];

fn parse_tools_from_script(text: &str) -> Vec<String> {
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("ENGINE_TOOLS=") {
            let value = rest.trim().trim_matches('"').trim_matches('\'');
            let list: Vec<String> = value.split_whitespace().map(|s| s.to_string()).filter(|s| !s.is_empty()).collect();
            if !list.is_empty() { return list; }
        }
    }
    Vec::new()
}

/// Tool names from update-llama.sh plus any extra llama-* binaries already in bin/.
pub fn engine_tools() -> Vec<String> {
    let script = fs::read_to_string(paths::base_dir().join("update-llama.sh")).unwrap_or_default();
    let mut tools = parse_tools_from_script(&script);
    if tools.is_empty() {
        tools = DEFAULT_ENGINE_TOOLS.iter().map(|s| s.to_string()).collect();
    }
    if let Ok(rd) = fs::read_dir(paths::base_dir().join("bin")) {
        let mut extras: Vec<String> = rd.flatten()
            .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
            .filter(|n| n.starts_with("llama-") && n != "llama-panel")
            .collect();
        extras.sort();
        for name in extras {
            if !tools.contains(&name) { tools.push(name); }
        }
    }
    tools
}

fn tool_ready(name: &str) -> bool {
    let path = paths::base_dir().join("bin").join(name);
    fs::metadata(&path)
        .map(|m| m.is_file() && (m.permissions().mode() & 0o111) != 0)
        .unwrap_or(false)
}

pub fn missing_tools() -> Vec<String> {
    engine_tools().into_iter().filter(|name| !tool_ready(name)).collect()
}

/// JSON status for every engine tool, metadata-only (does not execute binaries).
pub fn tools_json() -> String {
    let names = engine_tools();
    let ready_count = names.iter().filter(|n| tool_ready(n.as_str())).count();
    let mut items: Vec<String> = Vec::with_capacity(names.len());
    for name in &names {
        let name = name.as_str();
        let path = paths::base_dir().join("bin").join(name);
        let meta = fs::metadata(&path).ok();
        let exists = meta.as_ref().map(|m| m.is_file()).unwrap_or(false);
        let executable = meta.as_ref().map(|m| (m.permissions().mode() & 0o111) != 0).unwrap_or(false);
        let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let modified = meta.as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        items.push(format!(
            "{{\"name\":{},\"exists\":{},\"executable\":{},\"ready\":{},\"size\":{},\"modified\":{}}}",
            esc(name), exists, executable, exists && executable, size, modified
        ));
    }
    let missing: Vec<String> = names.iter().filter(|n| !tool_ready(n.as_str())).map(|n| esc(n.as_str())).collect();
    format!(
        "{{\"tools\":[{}],\"missing\":[{}],\"total\":{},\"ready\":{}}}",
        items.join(","), missing.join(","), names.len(), ready_count
    )
}

/// Commit hash embedded in the currently installed llama-server binary.
/// Cached by binary mtime and size so update checks do not spawn it each time.
pub fn local_engine_commit() -> Option<String> {
    let bin = paths::server_bin();
    let meta = fs::metadata(&bin).ok()?;
    let len = meta.len();
    let mtime = meta.modified().ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    {
        let g = lock(&LOCAL_COMMIT);
        if let Some((mt, ln, value)) = g.as_ref() {
            if *mt == mtime && *ln == len { return value.clone(); }
        }
    }
    let out = Command::new(&bin)
        .arg("--version")
        .env("LD_LIBRARY_PATH", paths::runtime_dir())
        .output().ok();
    let commit = out.and_then(|o| {
        let mut s = String::from_utf8_lossy(&o.stdout).into_owned();
        s.push_str(&String::from_utf8_lossy(&o.stderr));
        let idx = s.find("commit ")?;
        let hex: String = s[idx + 7..].chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        if hex.is_empty() { None } else { Some(hex) }
    });
    *lock(&LOCAL_COMMIT) = Some((mtime, len, commit.clone()));
    commit
}

/// Compute (total_gb, used_gb, available_gb) from /proc/meminfo kB values.
/// `used_gb` matches desktop system monitors (total - free - buffers - cache - reclaimable).
fn calc_ram_gb(total_kb: f64, free_kb: f64, buffers_kb: f64, cached_kb: f64, sreclaim_kb: f64, avail_kb: f64) -> (f64, f64, f64) {
    let round1 = |v: f64| (v * 10.0).round() / 10.0;
    let total = round1(total_kb / 1048576.0);
    let avail = round1(avail_kb / 1048576.0);
    let used = round1(((total_kb - free_kb - buffers_kb - cached_kb - sreclaim_kb) / 1048576.0).max(0.0));
    (total, used, avail)
}

fn build_hw_json(with_gpu: bool) -> String {
    let mut gpu_json = "null".to_string();
    if with_gpu {
        if let Ok(out) = Command::new("nvidia-smi")
            .args(["--query-gpu=name,memory.total,memory.used,temperature.gpu,utilization.gpu", "--format=csv,noheader,nounits"])
            .output()
        {
            if out.status.success() {
                let stdout = String::from_utf8_lossy(&out.stdout);
                if let Some(line) = stdout.lines().next() {
                    let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                    if parts.len() >= 5 {
                        let total = parts[1].parse::<f64>().unwrap_or(0.0);
                        let used = parts[2].parse::<f64>().unwrap_or(0.0);
                        gpu_json = format!(
                            "{{\"name\":{},\"vram_total_mib\":{},\"vram_used_mib\":{},\"temp_c\":{},\"util_pct\":{}}}",
                            esc(parts[0]), total, used, esc(parts[3]), esc(parts[4])
                        );
                    }
                }
            }
        }
    }
    let mut total_kb: f64 = 0.0;
    let mut free_kb: f64 = 0.0;
    let mut avail_kb: f64 = 0.0;
    let mut buffers_kb: f64 = 0.0;
    let mut cached_kb: f64 = 0.0;
    let mut sreclaim_kb: f64 = 0.0;
    if let Ok(mem) = fs::read_to_string("/proc/meminfo") {
        for line in mem.lines() {
            let kb = line.split_whitespace().nth(1).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
            if line.starts_with("MemTotal:") { total_kb = kb; }
            else if line.starts_with("MemFree:") { free_kb = kb; }
            else if line.starts_with("MemAvailable:") { avail_kb = kb; }
            else if line.starts_with("Buffers:") { buffers_kb = kb; }
            else if line.starts_with("Cached:") { cached_kb = kb; }
            else if line.starts_with("SReclaimable:") { sreclaim_kb = kb; }
        }
    }
    let (total_gb, used_gb, avail_gb) = calc_ram_gb(total_kb, free_kb, buffers_kb, cached_kb, sreclaim_kb, avail_kb);
    let threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    format!(
        "{{\"gpu\":{},\"ram\":{{\"total_gb\":{},\"used_gb\":{},\"available_gb\":{}}},\"cpu_threads\":{}}}",
        gpu_json, total_gb, used_gb, avail_gb, threads
    )
}

pub fn refresh_hw() -> String {
    let body = build_hw_json(true);
    *lock(&HW_CACHE) = Some((Instant::now(), body.clone()));
    body
}

/// Return cached hardware data; never spawn nvidia-smi on the request path.
pub fn hw_json() -> String {
    {
        let g = lock(&HW_CACHE);
        if let Some((t, body)) = g.as_ref() {
            if t.elapsed() < Duration::from_secs(15) { return body.clone(); }
        }
    }
    let body = build_hw_json(false);
    *lock(&HW_CACHE) = Some((Instant::now(), body.clone()));
    body
}

/// Refresh GPU and RAM statistics in the background so state polls stay fast.
pub fn start_hw_sampler() {
    if let Err(e) = thread::Builder::new()
        .name("hw-sampler".into())
        .stack_size(128 * 1024)
        .spawn(|| loop {
            refresh_hw();
            thread::sleep(Duration::from_secs(4));
        })
    {
        eprintln!("hardware sampler failed to start: {}", e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ram_formula_matches_proc_meminfo() {
        // sample values in kB (16 GiB machine)
        let (total, used, avail) = calc_ram_gb(16190112.0, 2426244.0, 44.0, 10258156.0, 172036.0, 12464048.0);
        assert!((total - 15.4).abs() < 0.1);
        assert!((avail - 11.9).abs() < 0.1);
        assert!((used - 3.2).abs() < 0.15);
    }

    #[test]
    fn build_command_core_and_optional_flags() {
        let mut cfg = Config::defaults();
        cfg.model = "/tmp/model.gguf".into();
        cfg.draft_model = "/tmp/draft.gguf".into();
        cfg.spec_type = "draft-dflash".into();
        cfg.flash_attn = "on".into();
        let cmd = build_command(&cfg);
        let joined = cmd.join(" ");
        assert!(joined.contains("--ctx-size 8192"));
        assert!(joined.contains("--gpu-layers 99"));
        assert!(joined.contains("--cache-type-k f16"));
        assert!(joined.contains("--kv-unified"));
        assert!(joined.contains("--flash-attn on"));
        assert!(joined.contains("--spec-type draft-dflash"));
        assert!(joined.contains("--reasoning-budget -1"));
        // defaults should NOT emit optional advanced flags
        assert!(!joined.contains("--cpu-moe"));
        assert!(!joined.contains("--load-mode"));
        assert!(!joined.contains("--dry-multiplier"));

        cfg.cpu_moe = true;
        cfg.n_cpu_moe = 12;
        cfg.load_mode = "mlock".into();
        cfg.dry_multiplier = 0.8;
        cfg.xtc_probability = 0.5;
        cfg.mirostat = 2;
        cfg.reasoning_preserve = false;
        let joined2 = build_command(&cfg).join(" ");
        assert!(joined2.contains("--cpu-moe"));
        assert!(joined2.contains("--n-cpu-moe 12"));
        assert!(joined2.contains("--load-mode mlock"));
        assert!(joined2.contains("--dry-multiplier 0.8"));
        assert!(joined2.contains("--dry-base 1.75"));
        assert!(joined2.contains("--xtc-probability 0.5"));
        assert!(joined2.contains("--mirostat 2"));
        assert!(joined2.contains("--no-reasoning-preserve"));
    }

    #[test]
    fn engine_tools_list_is_complete() {
        let tools = engine_tools();
        for name in ["llama-server", "llama-quantize", "llama-imatrix", "llama-export-lora", "llama-tokenize"] {
            assert!(tools.iter().any(|t| t == name));
        }
        assert!(!tools.iter().any(|t| t == "llama-panel"));
    }

    #[test]
    fn parses_tool_list_from_update_script() {
        let parsed = parse_tools_from_script("x=1\nENGINE_TOOLS=\"llama-server llama-finetune\"\n");
        assert_eq!(parsed, vec!["llama-server", "llama-finetune"]);
    }
}
