//! HTTP server, JSON API routes, SSE heartbeat and idle watchdog.
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant, UNIX_EPOCH};

use crate::config::{self, Config, Preset};
use crate::engine;
use crate::json::{esc, parse_json, J};
use crate::logs;
use crate::models;
use crate::paths;
use crate::update;

static LAST_ACTIVITY: Mutex<Option<Instant>> = Mutex::new(None);
static ACTIVE_SSE: AtomicUsize = AtomicUsize::new(0);
static SSE_SEEN: AtomicBool = AtomicBool::new(false);

fn touch_activity() {
    if let Ok(mut g) = LAST_ACTIVITY.lock() { *g = Some(Instant::now()); }
}
fn idle_seconds() -> f64 {
    LAST_ACTIVITY.lock().ok().and_then(|g| *g).map(|t| t.elapsed().as_secs_f64()).unwrap_or(0.0)
}

fn serve_events(mut st: TcpStream) {
    let _ = st.set_write_timeout(Some(Duration::from_secs(8)));
    let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\nX-Accel-Buffering: no\r\n\r\nretry: 1000\n\n";
    if st.write_all(head.as_bytes()).is_err() || st.flush().is_err() { return; }
    SSE_SEEN.store(true, Ordering::SeqCst);
    ACTIVE_SSE.fetch_add(1, Ordering::SeqCst);
    touch_activity();
    loop {
        thread::sleep(Duration::from_secs(4));
        touch_activity();
        if st.write_all(b": ping\n\n").is_err() || st.flush().is_err() { break; }
    }
    ACTIVE_SSE.fetch_sub(1, Ordering::SeqCst);
    touch_activity();
}

fn state_json() -> String {
    let (models_json, drafts_json, roots_json) = models::payload();
    format!(
        "{{\"engine\":{},\"models\":{},\"drafts\":{},\"model_roots\":{},\"presets\":{},\"profiles\":{},\"config\":{},\"hardware\":{},\"update\":{},\"panel_port\":{}}}",
        engine::engine_status_json(), models_json, drafts_json, roots_json,
        config::presets_json(), config::profiles_json(), config::load_config().to_json(),
        engine::hw_json(), update::update_status_json(), paths::panel_port()
    )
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

fn respond(mut st: TcpStream, code: u16, ctype: &str, body: &str) {
    let reason = match code { 200 => "OK", 400 => "Bad Request", 404 => "Not Found", _ => "Internal Server Error" };
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        code, reason, ctype, body.len()
    );
    let _ = st.write_all(head.as_bytes());
    let _ = st.write_all(body.as_bytes());
    let _ = st.flush();
}
fn json_resp(st: TcpStream, code: u16, body: &str) {
    respond(st, code, "application/json; charset=utf-8", body);
}
fn err_json(msg: &str) -> String { format!("{{\"error\":{}}}", esc(msg)) }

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

fn handle_connection(mut st: TcpStream) {
    let _ = st.set_read_timeout(Some(Duration::from_secs(15)));
    let _ = st.set_write_timeout(Some(Duration::from_secs(15)));
    let mut buf: Vec<u8> = Vec::with_capacity(4096);
    let mut tmp = [0u8; 2048];
    let mut header_end: Option<usize> = None;
    while buf.len() < 64 * 1024 {
        match st.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                    header_end = Some(pos + 4);
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let header_end = match header_end {
        Some(h) => h,
        None => { let _ = write!(st, "HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n"); return; }
    };
    let head_text = String::from_utf8_lossy(&buf[..header_end]).to_string();
    let mut lines = head_text.split("\r\n");
    let first = lines.next().unwrap_or("");
    let mut first_parts = first.split_whitespace();
    let method = first_parts.next().unwrap_or("GET").to_string();
    let target = first_parts.next().unwrap_or("/").to_string();
    let mut content_len: usize = 0;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse().unwrap_or(0);
            }
        }
    }
    let body_start = header_end;
    while buf.len() < body_start + content_len {
        match st.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
            Err(_) => break,
        }
    }
    let body = String::from_utf8_lossy(&buf[body_start..std::cmp::min(buf.len(), body_start + content_len)]).to_string();
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target.clone(), String::new()),
    };
    if std::env::var("PANEL_DEBUG").is_ok() {
        eprintln!("[req] {} {} len={}", method, path, content_len);
    }
    touch_activity();

    if method == "GET" {
        match path.as_str() {
            "/api/events" => { serve_events(st); return; }
            "/" | "/index.html" => respond(st, 200, "text/html; charset=utf-8", include_str!("../ui/dist/index.html")),
            "/icon.svg" | "/favicon.ico" => respond(st, 200, "image/svg+xml", include_str!("../../assets/llama-muse.svg")),
            "/api/ping" => json_resp(st, 200, "{\"ok\":true}"),
            "/api/state" => json_resp(st, 200, &state_json()),
            "/api/logs" => {
                let name = query_get(&query, "name").unwrap_or("server");
                let off = query_get(&query, "offset").and_then(|v| v.parse::<u64>().ok());
                json_resp(st, 200, &logs::read_log_json(name, off));
            }
            "/api/check_update" => {
                let force = matches!(query_get(&query, "force"), Some("1") | Some("true"));
                json_resp(st, 200, &update::check_update_json(force));
            }
            "/api/update_status" => json_resp(st, 200, &update::update_status_json()),
            "/api/changes" => json_resp(st, 200, &update::changes_json()),
            "/api/files" => json_resp(st, 200, &files_json()),
            _ => json_resp(st, 404, "{\"error\":\"not found\"}"),
        }
        return;
    }

    if method == "POST" {
        let j = parse_json(&body).unwrap_or(J::Null);
        match path.as_str() {
            "/api/config" => {
                let cfg = Config::from_body(&j);
                let cfg = config::save_config(&cfg);
                json_resp(st, 200, &format!("{{\"ok\":true,\"config\":{}}}", cfg.to_json()));
            }
            "/api/models/rescan" => {
                models::rescan();
                let (m, d, r) = models::payload();
                json_resp(st, 200, &format!("{{\"ok\":true,\"models\":{},\"drafts\":{},\"model_roots\":{}}}", m, d, r));
            }
            "/api/presets" => {
                let name = j.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let temperature = j.get("temperature").and_then(|v| v.as_f64()).unwrap_or(0.7);
                let top_p = j.get("top_p").and_then(|v| v.as_f64()).unwrap_or(0.95);
                let top_k = j.get("top_k").and_then(|v| v.as_f64()).map(|n| n.round() as i64).unwrap_or(40);
                let min_p = j.get("min_p").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let repeat_penalty = j.get("repeat_penalty").and_then(|v| v.as_f64()).unwrap_or(1.05);
                match config::save_preset(&name, temperature, top_p, top_k, min_p, repeat_penalty) {
                    Ok(()) => json_resp(st, 200, &format!("{{\"ok\":true,\"presets\":{}}}", config::presets_json())),
                    Err(e) => json_resp(st, 400, &err_json(&e)),
                }
            }
            "/api/presets/delete" => {
                let name = j.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                match config::delete_preset(&name) {
                    Ok(()) => json_resp(st, 200, &format!("{{\"ok\":true,\"presets\":{}}}", config::presets_json())),
                    Err(e) => json_resp(st, 400, &err_json(&e)),
                }
            }
            "/api/start" => match engine::start_engine(&j) {
                Ok(out) => json_resp(st, 200, &out),
                Err(e) => json_resp(st, 400, &err_json(&e)),
            },
            "/api/stop" => {
                let pids = engine::stop_engine();
                let arr = format!("[{}]", pids.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(","));
                json_resp(st, 200, &format!("{{\"ok\":true,\"stopped\":{}}}", arr));
            }
            "/api/files/save" => {
                let id = j.get("id").and_then(|v| v.as_str()).unwrap_or("");
                let data = j.get("data").cloned().unwrap_or(J::Null);
                match id {
                    "config" => {
                        if !matches!(data, J::Obj(_)) {
                            json_resp(st, 400, &err_json("config.json must be a JSON object"));
                        } else {
                            let cfg = Config::normalize(&data);
                            let cfg = config::save_config(&cfg);
                            json_resp(st, 200, &format!("{{\"ok\":true,\"config\":{}}}", cfg.to_json()));
                        }
                    }
                    "profiles" => {
                        if let J::Obj(items) = data {
                            let list: Vec<(String, Config)> = items.into_iter()
                                .map(|(k, v)| (k, Config::normalize(&v)))
                                .collect();
                            match config::replace_profiles(list) {
                                Ok(n) => json_resp(st, 200, &format!(
                                    "{{\"ok\":true,\"count\":{},\"profiles\":{}}}",
                                    n, config::profiles_json()
                                )),
                                Err(e) => json_resp(st, 400, &err_json(&e)),
                            }
                        } else {
                            json_resp(st, 400, &err_json("profiles.json must be a JSON object"));
                        }
                    }
                    "presets" => {
                        if let J::Arr(items) = data {
                            let mut list: Vec<Preset> = Vec::new();
                            for (i, item) in items.iter().enumerate() {
                                if !matches!(item, J::Obj(_)) {
                                    json_resp(st, 400, &err_json(&format!("Preset #{} must be a JSON object", i + 1)));
                                    return;
                                }
                                let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
                                if name.is_empty() || name.len() > 60 {
                                    json_resp(st, 400, &err_json(&format!("Preset #{} needs a name of 1-60 characters", i + 1)));
                                    return;
                                }
                                if name == "__custom__" {
                                    json_resp(st, 400, &err_json("The name '__custom__' is reserved"));
                                    return;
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
                                Ok(n) => json_resp(st, 200, &format!(
                                    "{{\"ok\":true,\"count\":{},\"presets\":{}}}",
                                    n, config::presets_json()
                                )),
                                Err(e) => json_resp(st, 400, &err_json(&e)),
                            }
                        } else {
                            json_resp(st, 400, &err_json("presets.json must be a JSON array"));
                        }
                    }
                    _ => json_resp(st, 400, &err_json("Unknown file id")),
                }
            }
            "/api/files/reset" => {
                let id = j.get("id").and_then(|v| v.as_str()).unwrap_or("");
                match id {
                    "config" => {
                        let cfg = config::save_config(&Config::defaults());
                        json_resp(st, 200, &format!("{{\"ok\":true,\"config\":{}}}", cfg.to_json()));
                    }
                    "profiles" => {
                        let n = config::reset_profiles();
                        json_resp(st, 200, &format!(
                            "{{\"ok\":true,\"count\":{},\"profiles\":{}}}",
                            n, config::profiles_json()
                        ));
                    }
                    "presets" => {
                        let n = config::reset_presets();
                        json_resp(st, 200, &format!(
                            "{{\"ok\":true,\"count\":{},\"presets\":{}}}",
                            n, config::presets_json()
                        ));
                    }
                    _ => json_resp(st, 400, &err_json("Unknown file id")),
                }
            }
            "/api/update" => match update::start_update() {
                Ok(out) => json_resp(st, 200, &out),
                Err(e) => json_resp(st, 400, &err_json(&e)),
            },
            _ => json_resp(st, 404, "{\"error\":\"not found\"}"),
        }
        return;
    }

    respond(st, 404, "text/plain; charset=utf-8", "not found");
}

pub fn run() {
    let _ = fs::create_dir_all(paths::logs_dir());
    config::seed_profiles();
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
    thread::spawn(|| loop {
        thread::sleep(Duration::from_secs(2));
        let idle = idle_seconds();
        let active = ACTIVE_SSE.load(Ordering::SeqCst);
        let seen = SSE_SEEN.load(Ordering::SeqCst);
        let limit = if active > 0 { 30.0 } else if seen { 12.0 } else { 45.0 };
        if idle > limit && !update::update_running() {
            engine::stop_engine();
            let _ = fs::remove_file(paths::panel_pid_file());
            std::process::exit(0);
        }
    });
    for stream in listener.incoming().flatten() {
        thread::spawn(move || handle_connection(stream));
    }
}
