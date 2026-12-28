//! Automatic GGUF model discovery, light metadata reading, split-shard
//! grouping, mmproj detection and draft-model candidates.
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::json::esc;
use crate::paths;

struct ModelEntry {
    path: String,
    name: String,
    size: u64,
    folder: String,
    mmprojs: Vec<String>,
    arch: String,
    meta_name: String,
    context_length: Option<u64>,
    suggested_draft: String,
    split_total: Option<u32>,
}

struct DraftEntry {
    path: String,
    name: String,
    size: u64,
    location: String,
    dedicated: bool,
}

#[derive(Clone)]
struct GgufMeta {
    arch: String,
    name: String,
    context_length: Option<u64>,
}

static MODELS_CACHE: Mutex<Option<(Instant, String, String, String)>> = Mutex::new(None);
/// Metadata cache keyed by (path, file size). Avoids re-reading GGUF headers on
/// every rescan while still picking up changed/new files automatically.
static META_CACHE: Mutex<Vec<(String, u64, Option<GgufMeta>)>> = Mutex::new(Vec::new());

fn cached_gguf_meta(path: &Path, size: u64) -> Option<GgufMeta> {
    let key = path.to_string_lossy().to_string();
    if let Ok(g) = META_CACHE.lock() {
        if let Some((_, sz, meta)) = g.iter().find(|(p, _, _)| p == &key) {
            if *sz == size { return meta.clone(); }
        }
    }
    let meta = read_gguf_meta(path);
    if let Ok(mut g) = META_CACHE.lock() {
        if let Some(item) = g.iter_mut().find(|(p, _, _)| p == &key) {
            item.1 = size;
            item.2 = meta.clone();
        } else {
            g.push((key, size, meta.clone()));
        }
    }
    meta
}

/// Force the next `payload()` call to rescan disk.
pub fn rescan() {
    if let Ok(mut g) = MODELS_CACHE.lock() {
        *g = None;
    }
}

fn read_u32_exact(r: &mut BufReader<File>) -> Option<u32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b).ok()?;
    Some(u32::from_le_bytes(b))
}
fn read_u64_exact(r: &mut BufReader<File>) -> Option<u64> {
    let mut b = [0u8; 8];
    r.read_exact(&mut b).ok()?;
    Some(u64::from_le_bytes(b))
}
fn skip_bytes(r: &mut BufReader<File>, n: u64) -> Option<()> {
    if n > (1u64 << 40) { return None; }
    r.seek(SeekFrom::Current(n as i64)).ok().map(|_| ())
}
fn read_string(r: &mut BufReader<File>, max: usize) -> Option<String> {
    let len = read_u64_exact(r)?;
    if len > max as u64 { return None; }
    let mut buf = vec![0u8; len as usize];
    r.read_exact(&mut buf).ok()?;
    Some(String::from_utf8_lossy(&buf).to_string())
}
fn skip_string(r: &mut BufReader<File>) -> Option<()> {
    let len = read_u64_exact(r)?;
    skip_bytes(r, len)
}

fn skip_value(r: &mut BufReader<File>, ty: u32) -> Option<()> {
    let fixed = |r: &mut BufReader<File>, n: u64| skip_bytes(r, n);
    match ty {
        0 | 1 | 7 => fixed(r, 1),
        2 | 3 => fixed(r, 2),
        4 | 5 | 6 => fixed(r, 4),
        10 | 11 | 12 => fixed(r, 8),
        8 => skip_string(r),
        9 => {
            let child = read_u32_exact(r)?;
            let count = read_u64_exact(r)?;
            if matches!(child, 0 | 1 | 7) { return fixed(r, count); }
            if matches!(child, 2 | 3) { return fixed(r, count.checked_mul(2)?); }
            if matches!(child, 4 | 5 | 6) { return fixed(r, count.checked_mul(4)?); }
            if matches!(child, 10 | 11 | 12) { return fixed(r, count.checked_mul(8)?); }
            if count > 2_000_000 { return None; }
            for _ in 0..count { skip_value(r, child)?; }
            Some(())
        }
        _ => None,
    }
}

/// Read a few useful metadata fields from a GGUF header; returns None on any
/// malformed/unsupported input (the caller just shows no extra metadata).
fn read_gguf_meta(path: &Path) -> Option<GgufMeta> {
    let f = File::open(path).ok()?;
    let size = f.metadata().ok()?.len();
    if size < 24 { return None; }
    let mut r = BufReader::new(f);
    let mut magic = [0u8; 4];
    r.read_exact(&mut magic).ok()?;
    if &magic != b"GGUF" { return None; }
    let _version = read_u32_exact(&mut r)?;
    let _tensor_count = read_u64_exact(&mut r)?;
    let kv_count = read_u64_exact(&mut r)?;
    let mut arch = String::new();
    let mut name = String::new();
    let mut context_length: Option<u64> = None;
    let max_keys = std::cmp::min(kv_count, 512);
    for _ in 0..max_keys {
        let key = read_string(&mut r, 4096)?;
        let vtype = read_u32_exact(&mut r)?;
        let want_ctx = !arch.is_empty() && key == format!("{}.context_length", arch);
        if key == "general.architecture" && vtype == 8 {
            arch = read_string(&mut r, 256)?;
        } else if key == "general.name" && vtype == 8 {
            name = read_string(&mut r, 512)?;
        } else if want_ctx {
            match vtype {
                4 => context_length = read_u32_exact(&mut r).map(|v| v as u64),
                10 => context_length = read_u64_exact(&mut r),
                2 => {
                    let mut b = [0u8; 2];
                    if r.read_exact(&mut b).is_ok() { context_length = Some(u16::from_le_bytes(b) as u64); }
                }
                _ => skip_value(&mut r, vtype)?,
            }
        } else {
            skip_value(&mut r, vtype)?;
        }
        if !arch.is_empty() && !name.is_empty() && context_length.is_some() {
            break;
        }
    }
    if arch.is_empty() && name.is_empty() && context_length.is_none() { return None; }
    Some(GgufMeta { arch, name, context_length })
}

fn split_info(fname: &str) -> Option<(u32, u32)> {
    let low = fname.to_lowercase();
    if !low.ends_with(".gguf") { return None; }
    let stem = &low[..low.len() - 5];
    let (left, right) = stem.rsplit_once("-of-")?;
    let total: u32 = right.parse().ok()?;
    let idx_str = left.rsplit('-').next()?;
    let idx: u32 = idx_str.parse().ok()?;
    Some((idx, total))
}

fn walk_gguf(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 8 { return; }
    let rd = match fs::read_dir(dir) { Ok(v) => v, Err(_) => return };
    for e in rd.flatten() {
        let p = e.path();
        match fs::metadata(&p) {
            Ok(m) if m.is_dir() => walk_gguf(&p, out, depth + 1),
            Ok(m) if m.is_file() => {
                if p.extension().map(|x| x.to_string_lossy().eq_ignore_ascii_case("gguf")).unwrap_or(false) {
                    out.push(p);
                }
            }
            _ => {}
        }
    }
}

fn is_mmproj(name_lower: &str) -> bool {
    name_lower.contains("mmproj") || name_lower.contains("projector")
}

fn is_draft_name(name_lower: &str) -> bool {
    name_lower.contains("draft") || name_lower.contains("dflash")
}

fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
}

fn tokens(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.len() >= 4)
        .map(|t| t.to_string())
        .filter(|t| !matches!(t.as_str(), "gguf" | "uncensored" | "chat" | "instruct" | "model" | "mini" | "large" | "small" | "draft" | "lowvram" | "dflash2" | "dflash"))
        .collect()
}

fn suggested_draft(model_name: &str, dedicated: &[DraftEntry]) -> String {
    let mt = tokens(model_name);
    if mt.is_empty() { return String::new(); }
    for d in dedicated {
        let dt = tokens(&d.name);
        if !dt.is_empty() && dt.iter().any(|t| mt.contains(t)) {
            return d.path.clone();
        }
    }
    String::new()
}

/// Returns `(models_json, drafts_json, model_roots_json)`.
pub fn payload() -> (String, String, String) {
    if let Ok(g) = MODELS_CACHE.lock() {
        if let Some((t, m, d, r)) = g.as_ref() {
            if t.elapsed() < Duration::from_secs(3) {
                return (m.clone(), d.clone(), r.clone());
            }
        }
    }

    let roots = paths::model_roots();
    let mut files: Vec<PathBuf> = Vec::new();
    for root in &roots {
        walk_gguf(root, &mut files, 0);
    }
    // Dedicated draft models live under llama.cpp-tuned/models.
    let draft_dir = paths::base_dir().join("models");
    if !roots.contains(&draft_dir) {
        walk_gguf(&draft_dir, &mut files, 0);
    }
    files.sort();
    files.dedup();

    let mut models: Vec<ModelEntry> = Vec::new();
    let mut dedicated_drafts: Vec<DraftEntry> = Vec::new();
    let mut seen_draft_paths: BTreeSet<String> = BTreeSet::new();

    for f in &files {
        let fname = f.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let low = fname.to_lowercase();
        if is_mmproj(&low) { continue; }
        if let Some((idx, _total)) = split_info(&fname) {
            if idx != 1 { continue; }
        }
        let size = fs::metadata(f).map(|m| m.len()).unwrap_or(0);
        let path_s = f.to_string_lossy().to_string();
        if is_draft_name(&low) {
            let loc = f.parent().and_then(|p| p.file_name()).map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            if seen_draft_paths.insert(path_s.clone()) {
                dedicated_drafts.push(DraftEntry {
                    path: path_s.clone(), name: stem(f), size, location: loc, dedicated: true,
                });
            }
            continue;
        }
        let parent = f.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let mut mmprojs: Vec<String> = Vec::new();
        if let Ok(rd) = fs::read_dir(&parent) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_lowercase();
                if n.ends_with(".gguf") && is_mmproj(&n) {
                    mmprojs.push(e.path().to_string_lossy().to_string());
                }
            }
        }
        mmprojs.sort();
        let folder = roots.iter()
            .find_map(|root| parent.strip_prefix(root).ok().map(|p| p.to_string_lossy().to_string()))
            .unwrap_or_else(|| parent.to_string_lossy().to_string());
        let split_total = split_info(&fname).map(|(_, total)| total);
        let meta = cached_gguf_meta(f, size);
        let arch = meta.as_ref().map(|m| m.arch.clone()).unwrap_or_default();
        let meta_name = meta.as_ref().map(|m| m.name.clone()).unwrap_or_default();
        let context_length = meta.and_then(|m| m.context_length);
        models.push(ModelEntry {
            path: path_s, name: stem(f), size, folder, mmprojs, arch, meta_name,
            context_length, suggested_draft: String::new(), split_total,
        });
    }

    models.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    // Dedicated drafts first, then all main models as possible draft choices.
    let mut drafts: Vec<DraftEntry> = Vec::new();
    for d in &dedicated_drafts {
        drafts.push(DraftEntry { path: d.path.clone(), name: d.name.clone(), size: d.size, location: d.location.clone(), dedicated: true });
    }
    for m in &models {
        if seen_draft_paths.insert(m.path.clone()) {
            drafts.push(DraftEntry {
                path: m.path.clone(), name: m.name.clone(), size: m.size,
                location: "model".into(), dedicated: false,
            });
        }
    }

    for m in &mut models {
        m.suggested_draft = suggested_draft(&m.name, &dedicated_drafts);
    }

    let models_json = format!(
        "[{}]",
        models.iter().map(|m| format!(
            "{{\"path\":{},\"name\":{},\"size\":{},\"folder\":{},\"has_mmproj\":{},\"mmprojs\":[{}],\"arch\":{},\"meta_name\":{},\"context_length\":{},\"suggested_draft\":{},\"split_total\":{}}}",
            esc(&m.path), esc(&m.name), m.size, esc(&m.folder),
            if m.mmprojs.is_empty() { "false" } else { "true" },
            m.mmprojs.iter().map(|p| esc(p)).collect::<Vec<_>>().join(","),
            esc(&m.arch), esc(&m.meta_name),
            m.context_length.map(|n| n.to_string()).unwrap_or_else(|| "null".into()),
            esc(&m.suggested_draft),
            m.split_total.map(|n| n.to_string()).unwrap_or_else(|| "null".into())
        )).collect::<Vec<_>>().join(",")
    );
    let drafts_json = format!(
        "[{}]",
        drafts.iter().map(|d| format!(
            "{{\"path\":{},\"name\":{},\"size\":{},\"location\":{},\"dedicated\":{}}}",
            esc(&d.path), esc(&d.name), d.size, esc(&d.location), d.dedicated
        )).collect::<Vec<_>>().join(",")
    );
    let roots_json = format!(
        "[{}]",
        roots.iter().map(|r| esc(&r.to_string_lossy())).collect::<Vec<_>>().join(",")
    );

    if let Ok(mut g) = MODELS_CACHE.lock() {
        *g = Some((Instant::now(), models_json.clone(), drafts_json.clone(), roots_json.clone()));
    }
    (models_json, drafts_json, roots_json)
}
