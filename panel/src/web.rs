//! HTTP server, JSON API routes, SSE heartbeat and idle watchdog.
use std::borrow::Cow;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant, UNIX_EPOCH};

use crate::config::{self, Config, Preset};
use crate::engine;
use crate::json::{esc, parse_json, J};
use crate::logs;
use crate::models;
use crate::paths;
use crate::update;

const MAX_HEADER: usize = 64 * 1024;
const MAX_BODY: usize = 4 * 1024 * 1024;
const MAX_CONNS: usize = 64;
const JSON_CT: &str = "application/json; charset=utf-8";

static START: OnceLock<Instant> = OnceLock::new();
static ACTIVITY_MS: AtomicU64 = AtomicU64::new(0);
static ACTIVE_SSE: AtomicUsize = AtomicUsize::new(0);
static SSE_SEEN: AtomicBool = AtomicBool::new(false);
static OPEN_CONNS: AtomicUsize = AtomicUsize::new(0);

struct ConnGuard;
impl Drop for ConnGuard {
    fn drop(&mut self) {
        OPEN_CONNS.fetch_sub(1, Ordering::Relaxed);
    }
}

fn elapsed_ms() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

fn touch_activity() {
    ACTIVITY_MS.store(elapsed_ms(), Ordering::Relaxed);
}

fn idle_seconds() -> f64 {
    let last = ACTIVITY_MS.load(Ordering::Relaxed);
    elapsed_ms().saturating_sub(last) as f64 / 1000.0
}

fn serve_events(st: &mut TcpStream) {
    let _ = st.set_write_timeout(Some(Duration::from_secs(8)));
    let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\nX-Accel-Buffering: no\r\n\r\nretry: 1000\n\n";
    if st.write_all(head.as_bytes()).is_err() || st.flush().is_err() { return; }
    SSE_SEEN.store(true, Ordering::Relaxed);
    ACTIVE_SSE.fetch_add(1, Ordering::Relaxed);
    touch_activity();
    loop {
        thread::sleep(Duration::from_secs(4));
        touch_activity();
        if st.write_all(b": ping\n\n").is_err() || st.flush().is_err() { break; }
    }
    ACTIVE_SSE.fetch_sub(1, Ordering::Relaxed);
    touch_activity();
}

fn state_json() -> String {
    let (models_json, drafts_json, roots_json) = models::payload();
    let engine_json = engine::engine_status_json();
    let presets_json = config::presets_json();
    let profiles_json = config::profiles_json();
    let config_json = config::config_json();
    let hw = engine::hw_json();
    let update_json = update::update_status_json();
    let mut out = String::with_capacity(
        256 + engine_json.len() + models_json.len() + drafts_json.len() + roots_json.len()
            + presets_json.len() + profiles_json.len() + config_json.len() + hw.len() + update_json.len()
    );
    out.push_str("{\"engine\":");
    out.push_str(&engine_json);
    out.push_str(",\"models\":");
    out.push_str(&models_json);
    out.push_str(",\"drafts\":");
    out.push_str(&drafts_json);
    out.push_str(",\"model_roots\":");
    out.push_str(&roots_json);
    out.push_str(",\"presets\":");
    out.push_str(&presets_json);
    out.push_str(",\"profiles\":");
    out.push_str(&profiles_json);
    out.push_str(",\"config\":");
    out.push_str(&config_json);
    out.push_str(",\"hardware\":");
    out.push_str(&hw);
    out.push_str(",\"update\":");
    out.push_str(&update_json);
    out.push_str(",\"panel_port\":");
    out.push_str(&paths::panel_port().to_string());
    out.push('}');
    out
}

fn query_get<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    for pair in query.split('&') {
        let mut it = pair.splitn(2, '=');
        let k = it.next()?;
        let v = it.next().unwrap_or("");
        if k == key { return Some(v); }
    }
    None
}

fn reason(code: u16) -> &'static str {
    match code {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        415 => "Unsupported Media Type",
        500 => "Internal Server Error",
        _ => "Error",
    }
}

fn send_bytes(st: &mut TcpStream, code: u16, ctype: &str, body: &[u8], keep_alive: bool) -> bool {
    let conn = if keep_alive { "keep-alive" } else { "close" };
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\nConnection: {}\r\n\r\n",
        code, reason(code), ctype, body.len(), conn
    );
    if st.write_all(head.as_bytes()).is_err() { return false; }
    if !body.is_empty() && st.write_all(body).is_err() { return false; }
    st.flush().is_ok()
}

fn send_response(st: &mut TcpStream, code: u16, ctype: &str, body: &str, keep_alive: bool) -> bool {
    send_bytes(st, code, ctype, body.as_bytes(), keep_alive)
}

fn err_json(msg: &str) -> String { format!("{{\"error\":{}}}", esc(msg)) }

fn host_allowed(host: &str, port: u16) -> bool {
    let h = host.trim().to_ascii_lowercase();
    let p = port.to_string();
    h == format!("127.0.0.1:{}", p) || h == format!("localhost:{}", p)
}

fn origin_allowed(origin: &str, port: u16) -> bool {
    let o = origin.trim();
    let p = port.to_string();
    o.eq_ignore_ascii_case(&format!("http://127.0.0.1:{}", p))
        || o.eq_ignore_ascii_case(&format!("http://localhost:{}", p))
}

fn content_type_ok(value: &str) -> bool {
    value.split(';').next().unwrap_or("").trim().eq_ignore_ascii_case("application/json")
}

fn parse_json_object(body: &str) -> Option<J> {
    match parse_json(body) {
        Some(j @ J::Obj(_)) => Some(j),
        _ => None,
    }
}

fn find_subslice(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() { return None; }
    hay.windows(needle.len()).position(|w| w == needle)
}

fn short_display_path(path: &std::path::Path) -> String {
    let s = path.to_string_lossy().to_string();
    if let Ok(home) = std::env::var("HOME") {
        let h = home.trim_end_matches('/');
        if !h.is_empty() {
            if s == h { return "~".into(); }
            if let Some(rest) = s.strip_prefix(h) {
                if rest.starts_with('/') { return format!("~{}", rest); }
            }
        }
    }
    s
}

fn file_entry_json(id: &str, name: &str, path: std::path::PathBuf) -> String {
    let meta = fs::metadata(&path).ok();
    let exists = meta.is_some();
    let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
    let modified = meta.as_ref()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let content = fs::read_to_string(&path).ok();
    let content_json = match content {
        Some(text) => esc(&text),
        None => "null".into(),
    };
    format!(
        "{{\"id\":{},\"name\":{},\"path\":{},\"exists\":{},\"size\":{},\"modified\":{},\"content\":{}}}",
        esc(id), esc(name), esc(&short_display_path(&path)), exists, size, modified, content_json
    )
}

fn files_json() -> String {
    let items = vec![
        file_entry_json("config", "config.json", paths::config_file()),
        file_entry_json("profiles", "profiles.json", paths::profiles_file()),
        file_entry_json("presets", "presets.json", paths::presets_file()),
    ];
    format!("{{\"files\":[{}]}}", items.join(","))
}

fn handle_post(path: &str, j: &J) -> (u16, String) {
    match path {
        "/api/config" => {
            let cfg = Config::from_body(j);
            match config::save_config(&cfg) {
                Ok(cfg) => (200, format!("{{\"ok\":true,\"config\":{}}}", cfg.to_json())),
                Err(e) => (500, err_json(&e)),
            }
        }
        "/api/models/rescan" => {
            models::rescan();
            let (m, d, r) = models::payload();
            (
                200,
                format!("{{\"ok\":true,\"models\":{},\"drafts\":{},\"model_roots\":{}}}", &*m, &*d, &*r),
            )
        }
        "/api/presets" => {
            let name = j.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let temperature = j.get("temperature").and_then(|v| v.as_f64()).unwrap_or(0.7);
            let top_p = j.get("top_p").and_then(|v| v.as_f64()).unwrap_or(0.95);
            let top_k = j.get("top_k").and_then(|v| v.as_f64()).map(|n| n.round() as i64).unwrap_or(40);
            let min_p = j.get("min_p").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let repeat_penalty = j.get("repeat_penalty").and_then(|v| v.as_f64()).unwrap_or(1.05);
            match config::save_preset(&name, temperature, top_p, top_k, min_p, repeat_penalty) {
                Ok(()) => (200, format!("{{\"ok\":true,\"presets\":{}}}", config::presets_json())),
                Err(e) => (400, err_json(&e)),
            }
        }
        "/api/presets/delete" => {
            let name = j.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            match config::delete_preset(&name) {
                Ok(()) => (200, format!("{{\"ok\":true,\"presets\":{}}}", config::presets_json())),
                Err(e) => (400, err_json(&e)),
            }
        }
        "/api/start" => match engine::start_engine(j) {
            Ok(out) => (200, out),
            Err(e) => (400, err_json(&e)),
        },
        "/api/stop" => {
            let pids = engine::stop_engine();
            let mut arr = String::new();
            for (i, p) in pids.iter().enumerate() {
                if i > 0 { arr.push(','); }
                arr.push_str(&p.to_string());
            }
            (200, format!("{{\"ok\":true,\"stopped\":[{}]}}", arr))
        }
        "/api/files/save" => {
            let id = j.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let data = j.get("data").cloned().unwrap_or(J::Null);
            match id {
                "config" => {
                    if !matches!(data, J::Obj(_)) {
                        return (400, err_json("config.json must be a JSON object"));
                    }
                    let cfg = Config::normalize(&data);
                    match config::save_config(&cfg) {
                        Ok(cfg) => (200, format!("{{\"ok\":true,\"config\":{}}}", cfg.to_json())),
                        Err(e) => (500, err_json(&e)),
                    }
                }
                "profiles" => {
                    if let J::Obj(items) = data {
                        let list: Vec<(String, Config)> = items.into_iter()
                            .map(|(k, v)| (k, Config::normalize(&v)))
                            .collect();
                        match config::replace_profiles(list) {
                            Ok(n) => (
                                200,
                                format!("{{\"ok\":true,\"count\":{},\"profiles\":{}}}", n, config::profiles_json()),
                            ),
                            Err(e) => (500, err_json(&e)),
                        }
                    } else {
                        (400, err_json("profiles.json must be a JSON object"))
                    }
                }
                "presets" => {
                    if let J::Arr(items) = data {
                        let mut list: Vec<Preset> = Vec::with_capacity(items.len());
                        for (i, item) in items.iter().enumerate() {
                            if !matches!(item, J::Obj(_)) {
                                return (400, err_json(&format!("Preset #{} must be a JSON object", i + 1)));
                            }
                            let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
                            if name.is_empty() || name.len() > 60 {
                                return (400, err_json(&format!("Preset #{} needs a name of 1-60 characters", i + 1)));
                            }
                            if name == "__custom__" {
                                return (400, err_json("The name '__custom__' is reserved"));
                            }
                            list.push(Preset {
                                name,
                                temperature: item.get("temperature").and_then(|v| v.as_f64()).unwrap_or(0.7),
                                top_p: item.get("top_p").and_then(|v| v.as_f64()).unwrap_or(0.95),
                                top_k: item.get("top_k").and_then(|v| v.as_f64()).map(|n| n.round() as i64).unwrap_or(40),
                                min_p: item.get("min_p").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                repeat_penalty: item.get("repeat_penalty").and_then(|v| v.as_f64()).unwrap_or(1.05),
                            });
                        }
                        match config::replace_presets(list) {
                            Ok(n) => (
                                200,
                                format!("{{\"ok\":true,\"count\":{},\"presets\":{}}}", n, config::presets_json()),
                            ),
                            Err(e) => (400, err_json(&e)),
                        }
                    } else {
                        (400, err_json("presets.json must be a JSON array"))
                    }
                }
                _ => (400, err_json("Unknown file id")),
            }
        }
        "/api/files/reset" => {
            let id = j.get("id").and_then(|v| v.as_str()).unwrap_or("");
            match id {
                "config" => match config::save_config(&Config::defaults()) {
                    Ok(cfg) => (200, format!("{{\"ok\":true,\"config\":{}}}", cfg.to_json())),
                    Err(e) => (500, err_json(&e)),
                },
                "profiles" => match config::reset_profiles() {
                    Ok(n) => (
                        200,
                        format!("{{\"ok\":true,\"count\":{},\"profiles\":{}}}", n, config::profiles_json()),
                    ),
                    Err(e) => (500, err_json(&e)),
                },
                "presets" => match config::reset_presets() {
                    Ok(n) => (
                        200,
                        format!("{{\"ok\":true,\"count\":{},\"presets\":{}}}", n, config::presets_json()),
                    ),
                    Err(e) => (500, err_json(&e)),
                },
                _ => (400, err_json("Unknown file id")),
            }
        }
        "/api/update" => match update::start_update() {
            Ok(out) => (200, out),
            Err(e) => (400, err_json(&e)),
        },
        _ => (404, "{\"error\":\"not found\"}".to_string()),
    }
}

fn handle_connection(mut st: TcpStream) {
    let _ = st.set_nodelay(true);
    let _ = st.set_read_timeout(Some(Duration::from_secs(20)));
    let _ = st.set_write_timeout(Some(Duration::from_secs(15)));
    let mut buf: Vec<u8> = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];

    loop {
        let header_end = loop {
            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                break pos + 4;
            }
            if buf.len() >= MAX_HEADER {
                let _ = send_response(&mut st, 400, "text/plain; charset=utf-8", "request header too large", false);
                return;
            }
            match st.read(&mut tmp) {
                Ok(0) => return,
                Ok(n) => buf.extend_from_slice(&tmp[..n]),
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(_) => return,
            }
        };

        let head = String::from_utf8_lossy(&buf[..header_end]);
        let mut lines = head.split("\r\n");
        let first = lines.next().unwrap_or("");
        let mut parts = first.split_whitespace();
        let method = parts.next().unwrap_or("").to_string();
        let target = parts.next().unwrap_or("").to_string();
        let version = parts.next().unwrap_or("HTTP/1.0").to_string();
        if method.is_empty() || !target.starts_with('/') || !version.starts_with("HTTP/") {
            let _ = send_response(&mut st, 400, "text/plain; charset=utf-8", "bad request", false);
            return;
        }
        let mut content_len: usize = 0;
        let mut bad_header = false;
        let mut has_content_length = false;
        let mut conn_close = false;
        let mut conn_keep = false;
        let mut host: Option<String> = None;
        let mut origin: Option<String> = None;
        let mut content_type: Option<String> = None;
        for line in lines {
            if let Some((k, v)) = line.split_once(':') {
                let k = k.trim();
                let v = v.trim();
                if k.eq_ignore_ascii_case("content-length") {
                    if has_content_length { bad_header = true; }
                    has_content_length = true;
                    match v.parse::<usize>() {
                        Ok(n) => content_len = n,
                        Err(_) => bad_header = true,
                    }
                } else if k.eq_ignore_ascii_case("connection") {
                    for token in v.split(',') {
                        let t = token.trim();
                        if t.eq_ignore_ascii_case("close") { conn_close = true; }
                        if t.eq_ignore_ascii_case("keep-alive") { conn_keep = true; }
                    }
                } else if k.eq_ignore_ascii_case("host") {
                    if host.is_some() { bad_header = true; } else { host = Some(v.to_string()); }
                } else if k.eq_ignore_ascii_case("origin") {
                    if origin.is_some() { bad_header = true; } else { origin = Some(v.to_string()); }
                } else if k.eq_ignore_ascii_case("content-type") {
                    if content_type.is_some() { bad_header = true; } else { content_type = Some(v.to_string()); }
                }
            }
        }
        if bad_header {
            let _ = send_response(&mut st, 400, "text/plain; charset=utf-8", "bad request headers", false);
            return;
        }
        let expected_port = paths::panel_port();
        if !host.as_deref().map(|h| host_allowed(h, expected_port)).unwrap_or(false) {
            let _ = send_response(&mut st, 403, JSON_CT, &err_json("Host not allowed"), false);
            return;
        }
        if method.eq_ignore_ascii_case("POST") {
            if let Some(o) = origin.as_deref() {
                if !origin_allowed(o, expected_port) {
                    let _ = send_response(&mut st, 403, JSON_CT, &err_json("Origin not allowed"), false);
                    return;
                }
            }
            if !content_type.as_deref().map(content_type_ok).unwrap_or(false) {
                let _ = send_response(&mut st, 415, JSON_CT, &err_json("Content-Type must be application/json"), false);
                return;
            }
        }
        if content_len > MAX_BODY {
            let _ = send_response(&mut st, 413, "text/plain; charset=utf-8", "request body too large", false);
            return;
        }
        let total = match header_end.checked_add(content_len) {
            Some(t) if t <= MAX_HEADER + MAX_BODY => t,
            _ => {
                let _ = send_response(&mut st, 413, "text/plain; charset=utf-8", "request too large", false);
                return;
            }
        };
        while buf.len() < total {
            match st.read(&mut tmp) {
                Ok(0) => return,
                Ok(n) => buf.extend_from_slice(&tmp[..n]),
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(_) => return,
            }
        }
        let body = String::from_utf8_lossy(&buf[header_end..total]).to_string();
        let (path, query) = match target.split_once('?') {
            Some((p, q)) => (p.to_string(), q.to_string()),
            None => (target.clone(), String::new()),
        };
        let keep_alive = if version.eq_ignore_ascii_case("HTTP/1.1") {
            !conn_close
        } else {
            conn_keep && !conn_close
        };
        if std::env::var("PANEL_DEBUG").is_ok() {
            eprintln!("[req] {} {} len={}", method, path, content_len);
        }
        touch_activity();

        if method == "GET" {
            if path == "/api/events" {
                serve_events(&mut st);
                return;
            }
            if path == "/icon.png" || path == "/favicon.ico" {
                if !send_bytes(&mut st, 200, "image/png", include_bytes!("../../assets/icon.png"), keep_alive) || !keep_alive {
                    return;
                }
            } else {
            let (code, ctype, resp): (u16, &str, Cow<'static, str>) = match path.as_str() {
                "/" | "/index.html" => (200, "text/html; charset=utf-8", Cow::Borrowed(include_str!("../ui/dist/index.html"))),
                "/icon.svg" => (200, "image/svg+xml", Cow::Borrowed(include_str!("../../assets/llama-muse.svg"))),
                "/api/ping" => (200, JSON_CT, Cow::Borrowed("{\"ok\":true}")),
                "/api/state" => (200, JSON_CT, Cow::Owned(state_json())),
                "/api/logs" => {
                    let name = query_get(&query, "name").unwrap_or("server");
                    let off = query_get(&query, "offset").and_then(|v| v.parse::<u64>().ok());
                    (200, JSON_CT, Cow::Owned(logs::read_log_json(name, off)))
                }
                "/api/check_update" => {
                    let force = matches!(query_get(&query, "force"), Some("1") | Some("true"));
                    (200, JSON_CT, Cow::Owned(update::check_update_json(force)))
                }
                "/api/update_status" => (200, JSON_CT, Cow::Owned(update::update_status_json())),
                "/api/changes" => (200, JSON_CT, Cow::Owned(update::changes_json())),
                "/api/files" => (200, JSON_CT, Cow::Owned(files_json())),
                "/api/tools" => (200, JSON_CT, Cow::Owned(engine::tools_json())),
                _ => (404, JSON_CT, Cow::Borrowed("{\"error\":\"not found\"}")),
            };
            if !send_response(&mut st, code, ctype, resp.as_ref(), keep_alive) || !keep_alive {
                return;
            }
            }
        } else if method == "POST" {
            let j = match parse_json_object(&body) {
                Some(j) => j,
                None => {
                    let _ = send_response(&mut st, 400, JSON_CT, &err_json("Request body must be a JSON object"), false);
                    return;
                }
            };
            let (code, resp) = handle_post(&path, &j);
            if !send_response(&mut st, code, JSON_CT, &resp, keep_alive) || !keep_alive {
                return;
            }
        } else {
            let _ = send_response(&mut st, 405, "text/plain; charset=utf-8", "method not allowed", false);
            return;
        }

        if buf.len() == total {
            buf.clear();
        } else {
            buf.drain(..total);
        }
    }
}

pub fn run() {
    if let Err(e) = fs::create_dir_all(paths::logs_dir()) {
        eprintln!("failed to create log directory: {}", e);
    }
    elapsed_ms();
    touch_activity();
    config::seed_profiles();
    let _warm_models = models::payload();
    engine::start_hw_sampler();
    models::start_scanner();

    let port = paths::panel_port();
    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("bind 127.0.0.1:{} failed: {}", port, e);
            std::process::exit(1);
        }
    };
    println!("Llama Control panel (Rust): http://127.0.0.1:{}", port);
    touch_activity();
    if let Err(e) = thread::Builder::new()
        .name("watchdog".into())
        .stack_size(128 * 1024)
        .spawn(|| loop {
            thread::sleep(Duration::from_secs(2));
            let idle = idle_seconds();
            let active = ACTIVE_SSE.load(Ordering::Relaxed);
            let seen = SSE_SEEN.load(Ordering::Relaxed);
            let limit = if active > 0 { 30.0 } else if seen { 12.0 } else { 45.0 };
            if idle > limit && !update::update_running() {
                engine::stop_engine();
                let _ = fs::remove_file(paths::panel_pid_file());
                std::process::exit(0);
            }
        })
    {
        eprintln!("watchdog failed to start: {}", e);
    }
    for stream in listener.incoming().flatten() {
        if OPEN_CONNS.fetch_add(1, Ordering::Relaxed) >= MAX_CONNS {
            OPEN_CONNS.fetch_sub(1, Ordering::Relaxed);
            drop(stream);
            continue;
        }
        let spawned = thread::Builder::new()
            .name("http".into())
            .stack_size(512 * 1024)
            .spawn(move || {
                let _guard = ConnGuard;
                handle_connection(stream);
            });
        if let Err(e) = spawned {
            OPEN_CONNS.fetch_sub(1, Ordering::Relaxed);
            eprintln!("failed to spawn connection thread: {}", e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn raw_request(req: &str) -> String {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind test listener");
        let addr = listener.local_addr().expect("local addr");
        let handle = std::thread::spawn(move || {
            if let Ok((stream, _)) = listener.accept() {
                handle_connection(stream);
            }
        });
        let mut stream = TcpStream::connect(addr).expect("connect test server");
        stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
        stream.write_all(req.as_bytes()).expect("write request");
        let mut out = Vec::new();
        stream.read_to_end(&mut out).ok();
        handle.join().expect("server thread");
        String::from_utf8_lossy(&out).to_string()
    }

    fn request(method: &str, path: &str, headers: &str, body: &str) -> String {
        let port = paths::panel_port();
        let mut out = format!("{} {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n", method, path, port);
        out.push_str(headers);
        if !headers.is_empty() && !headers.ends_with("\r\n") { out.push_str("\r\n"); }
        out.push_str(&format!("Content-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body));
        out
    }

    #[test]
    fn http_icon_png_serves_png() {
        let resp = raw_request(&request("GET", "/icon.png", "", ""));
        assert!(resp.starts_with("HTTP/1.1 200 OK"), "{}", resp);
        assert!(resp.contains("Content-Type: image/png"), "{}", resp);
    }

    #[test]
    fn http_tools_lists_every_engine_tool() {
        let resp = raw_request(&request("GET", "/api/tools", "", ""));
        assert!(resp.starts_with("HTTP/1.1 200 OK"), "{}", resp);
        for name in engine::engine_tools() {
            assert!(resp.contains(&name), "missing {} in /api/tools", name);
        }
    }

    #[test]
    fn http_ping_accepts_loopback_host() {
        let resp = raw_request(&request("GET", "/api/ping", "", ""));
        assert!(resp.starts_with("HTTP/1.1 200 OK"), "{}", resp);
        assert!(resp.contains("{\"ok\":true}"));
    }

    #[test]
    fn http_rejects_foreign_host() {
        let port = paths::panel_port();
        let req = format!("GET /api/ping HTTP/1.1\r\nHost: evil.example\r\nConnection: close\r\n\r\n");
        let resp = raw_request(&req);
        assert!(resp.starts_with("HTTP/1.1 403 Forbidden"), "{}", resp);
        let req_wrong_port = format!("GET /api/ping HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n", port.wrapping_add(1));
        assert!(raw_request(&req_wrong_port).starts_with("HTTP/1.1 403 Forbidden"));
    }

    #[test]
    fn post_rejects_foreign_origin() {
        let resp = raw_request(&request(
            "POST", "/api/files/save",
            "Origin: http://evil.example\r\nContent-Type: application/json\r\n",
            "{\"id\":\"unknown\",\"data\":{}}",
        ));
        assert!(resp.starts_with("HTTP/1.1 403 Forbidden"), "{}", resp);
    }

    #[test]
    fn post_requires_json_content_type() {
        let port = paths::panel_port();
        let origin = format!("Origin: http://127.0.0.1:{}\r\n", port);
        let resp = raw_request(&request(
            "POST", "/api/files/save",
            &format!("{}Content-Type: text/plain\r\n", origin),
            "{\"id\":\"unknown\",\"data\":{}}",
        ));
        assert!(resp.starts_with("HTTP/1.1 415 Unsupported Media Type"), "{}", resp);
    }

    #[test]
    fn post_rejects_invalid_or_non_object_json() {
        let resp = raw_request(&request(
            "POST", "/api/config",
            "Content-Type: application/json\r\n",
            "{\"config\":",
        ));
        assert!(resp.starts_with("HTTP/1.1 400 Bad Request"), "{}", resp);
        assert!(resp.contains("Request body must be a JSON object"));
        let arr = raw_request(&request("POST", "/api/config", "Content-Type: application/json\r\n", "[]"));
        assert!(arr.starts_with("HTTP/1.1 400 Bad Request"), "{}", arr);
    }

    #[test]
    fn post_accepts_same_origin_json_and_rejects_bad_file_id() {
        let port = paths::panel_port();
        let origin = format!("Origin: http://localhost:{}\r\n", port);
        let resp = raw_request(&request(
            "POST", "/api/files/save",
            &format!("{}Content-Type: application/json; charset=utf-8\r\n", origin),
            "{\"id\":\"unknown\",\"data\":{}}",
        ));
        assert!(resp.starts_with("HTTP/1.1 400 Bad Request"), "{}", resp);
        assert!(resp.contains("Unknown file id"), "{}", resp);
    }
}
