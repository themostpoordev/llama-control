//! Paths and constants for Llama Control.
use std::env;
use std::path::PathBuf;
use std::sync::OnceLock;

pub const ENGINE_HOST: &str = "127.0.0.1";
pub const ENGINE_PORT: u16 = 8080;
pub const LLAMA_REPO: &str = "https://github.com/ggml-org/llama.cpp.git";

static BASE: OnceLock<PathBuf> = OnceLock::new();

pub fn base_dir() -> &'static PathBuf {
    BASE.get_or_init(|| {
        if let Ok(exe) = env::current_exe() {
            let exe = exe.canonicalize().unwrap_or(exe);
            if let Some(base) = exe.parent().and_then(|p| p.parent()) {
                return base.to_path_buf();
            }
        }
        PathBuf::from(env::var("PWD").unwrap_or_else(|_| ".".into()))
    })
}

pub fn panel_dir() -> PathBuf { base_dir().join("panel") }
pub fn logs_dir() -> PathBuf { base_dir().join("logs") }
pub fn models_default_root() -> PathBuf {
    base_dir().parent().map(|p| p.join("models")).unwrap_or_else(|| base_dir().join("models"))
}
pub fn server_bin() -> PathBuf { base_dir().join("bin").join("llama-server") }
pub fn runtime_dir() -> PathBuf { base_dir().join("runtime") }
pub fn pid_file() -> PathBuf { logs_dir().join("server.pid") }
pub fn active_file() -> PathBuf { logs_dir().join("active-config.json") }
pub fn server_log() -> PathBuf { logs_dir().join("server.log") }
pub fn update_pid_file() -> PathBuf { logs_dir().join("update.pid") }
pub fn update_log() -> PathBuf { logs_dir().join("update.log") }
pub fn config_file() -> PathBuf { panel_dir().join("config.json") }
pub fn profiles_file() -> PathBuf { panel_dir().join("profiles.json") }
pub fn presets_file() -> PathBuf { panel_dir().join("presets.json") }
pub fn panel_pid_file() -> PathBuf { logs_dir().join("panel.pid") }

pub fn panel_port() -> u16 {
    env::var("LLAMA_PANEL_PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(8090)
}

/// Directories scanned for GGUF models. Defaults to `~/LLM_Ai/models`;
/// extra directories can be appended with `LLAMA_MODEL_DIRS=/a:/b`.
pub fn model_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = vec![models_default_root()];
    if let Ok(extra) = env::var("LLAMA_MODEL_DIRS") {
        for part in extra.split(':') {
            let p = PathBuf::from(part.trim());
            if !part.trim().is_empty() && !roots.contains(&p) {
                roots.push(p);
            }
        }
    }
    roots
}
