//! Engine update checking, GitHub changelog and update process management.
use std::fs::{self, OpenOptions};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::engine::{local_engine_commit, now_secs, pid_alive, proc_cmdline_pub, read_pid_file};
use crate::json::{esc, parse_json, trunc_chars, J};
use crate::paths;

static UPDATE_CHILD: Mutex<Option<Child>> = Mutex::new(None);
static UPDATE_EXIT: Mutex<Option<i32>> = Mutex::new(None);
static UPDATE_STARTED: Mutex<Option<f64>> = Mutex::new(None);
static UPDATE_FINISHED: Mutex<Option<f64>> = Mutex::new(None);
static UPDATE_CHECK_CACHE: Mutex<Option<(Instant, String)>> = Mutex::new(None);
static CHANGES_CACHE: Mutex<Option<(Instant, String, String)>> = Mutex::new(None);

pub fn invalidate_check_cache() {
    if let Ok(mut g) = UPDATE_CHECK_CACHE.lock() { *g = None; }
}

pub fn check_update_json(force: bool) -> String {
    if !force {
        if let Ok(g) = UPDATE_CHECK_CACHE.lock() {
            if let Some((t, body)) = g.as_ref() {
                if t.elapsed() < Duration::from_secs(30) { return body.clone(); }
            }
        }
    }
    let local = local_engine_commit();
    let remote: Option<String>;
    let mut err: Option<String> = None;
    match Command::new("timeout")
        .args(["15", "git", "ls-remote", paths::LLAMA_REPO, "refs/heads/master"])
        .output()
    {
        Ok(o) => {
            let stdout = String::from_utf8_lossy(&o.stdout);
            let first = stdout.lines().next().unwrap_or("");
            let tok = first.split_whitespace().next().unwrap_or("");
            if tok.len() >= 7 { remote = Some(tok[..7].to_string()); }
            else {
                remote = None;
                if !o.status.success() { err = Some(format!("git exited {}", o.status.code().unwrap_or(-1))); }
            }
        }
        Err(e) => { remote = None; err = Some(e.to_string()); }
    }
    let missing_tools = crate::engine::missing_tools();
    let tools_total = crate::engine::engine_tools().len();
    let update_available = matches!((&local, &remote), (Some(l), Some(r)) if l != r)
        || (!missing_tools.is_empty() && remote.is_some());
    let local_s = local.map(|v| esc(&v)).unwrap_or_else(|| "null".into());
    let remote_s = remote.map(|v| esc(&v)).unwrap_or_else(|| "null".into());
    let err_s = err.map(|v| esc(&v)).unwrap_or_else(|| "null".into());
    let missing_s: Vec<String> = missing_tools.iter().map(|n| esc(n)).collect();
    let body = format!(
        "{{\"local\":{},\"remote\":{},\"update_available\":{},\"error\":{},\"checked_at\":{},\"tools_missing\":[{}],\"tools_total\":{}}}",
        local_s, remote_s, update_available, err_s, now_secs(), missing_s.join(","), tools_total
    );
    if let Ok(mut g) = UPDATE_CHECK_CACHE.lock() { *g = Some((Instant::now(), body.clone())); }
    body
}

fn changes_error(local: &str, remote: &str, html_url: &str, msg: &str) -> String {
    format!(
        "{{\"local\":{},\"remote\":{},\"up_to_date\":false,\"error\":{},\"html_url\":{},\"commits\":[],\"files\":[],\"stats\":null,\"total_commits\":0}}",
        esc(local), esc(remote), esc(msg), esc(html_url)
    )
}

pub fn changes_json() -> String {
    let upd_text = check_update_json(false);
    let upd = match parse_json(&upd_text) {
        Some(v) => v,
        None => return changes_error("", "", "https://github.com/ggml-org/llama.cpp/commits/master", "update info unavailable"),
    };
    let local = upd.get("local").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let remote = upd.get("remote").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let web_url = if !local.is_empty() && !remote.is_empty() {
        format!("https://github.com/ggml-org/llama.cpp/compare/{}...{}", local, remote)
    } else {
        "https://github.com/ggml-org/llama.cpp/commits/master".to_string()
    };
    if local.is_empty() || remote.is_empty() {
        return changes_error(&local, &remote, &web_url, "Could not check the latest commit");
    }
    if local == remote {
        return format!(
            "{{\"local\":{},\"remote\":{},\"up_to_date\":true,\"error\":null,\"html_url\":{},\"commits\":[],\"files\":[],\"stats\":null,\"total_commits\":0}}",
            esc(&local), esc(&remote), esc("https://github.com/ggml-org/llama.cpp/commits/master")
        );
    }
    let cache_key = format!("{}...{}", local, remote);
    if let Ok(g) = CHANGES_CACHE.lock() {
        if let Some((t, k, body)) = g.as_ref() {
            if k == &cache_key && t.elapsed() < Duration::from_secs(300) { return body.clone(); }
        }
    }
    let api = format!("https://api.github.com/repos/ggml-org/llama.cpp/compare/{}...{}", local, remote);
    let out = match Command::new("curl")
        .args(["-fsSL", "--max-time", "25", "-H", "Accept: application/vnd.github+json", &api])
        .output()
    {
        Ok(o) => o,
        Err(e) => return changes_error(&local, &remote, &web_url, &format!("Could not reach the GitHub API: {}", e)),
    };
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let detail = stderr.lines().last().unwrap_or("curl failed");
        let msg = format!("GitHub API returned an error ({}). This may be a rate limit. Try again later, or open the diff on GitHub.", detail.chars().take(120).collect::<String>());
        return changes_error(&local, &remote, &web_url, &msg);
    }
    let body_text = String::from_utf8_lossy(&out.stdout).to_string();
    let root = match parse_json(&body_text) {
        Some(v) => v,
        None => return changes_error(&local, &remote, &web_url, "Could not parse the JSON from GitHub"),
    };

    let mut commits_entries: Vec<String> = Vec::new();
    let mut commit_count = 0usize;
    if let Some(J::Arr(arr)) = root.get("commits") {
        commit_count = arr.len();
        for c in arr.iter().take(40) {
            let sha = c.get("sha").and_then(|v| v.as_str()).unwrap_or_default();
            let short: String = sha.chars().take(7).collect();
            let msg = c.get("commit").and_then(|x| x.get("message")).and_then(|v| v.as_str()).unwrap_or_default();
            let mut lines = msg.lines();
            let subject = lines.next().unwrap_or("");
            let rest: String = lines.collect::<Vec<_>>().join("\n");
            let author = c.get("commit").and_then(|x| x.get("author")).and_then(|a| a.get("name")).and_then(|v| v.as_str()).unwrap_or("");
            let date = c.get("commit").and_then(|x| x.get("author")).and_then(|a| a.get("date")).and_then(|v| v.as_str()).unwrap_or("");
            let url = c.get("html_url").and_then(|v| v.as_str()).map(|s| s.to_string())
                .unwrap_or_else(|| format!("https://github.com/ggml-org/llama.cpp/commit/{}", sha));
            commits_entries.push(format!(
                "{{\"sha\":{},\"short\":{},\"subject\":{},\"body\":{},\"author\":{},\"date\":{},\"url\":{}}}",
                esc(sha), esc(&short), esc(subject), esc(&trunc_chars(rest.trim(), 1200)),
                esc(author), esc(date), esc(&url)
            ));
        }
    }

    let mut files_entries: Vec<String> = Vec::new();
    let mut file_add_sum: i64 = 0;
    let mut file_del_sum: i64 = 0;
    let mut file_total_sum: i64 = 0;
    if let Some(J::Arr(arr)) = root.get("files") {
        for f in arr.iter().take(40) {
            let filename = f.get("filename").and_then(|v| v.as_str()).unwrap_or_default();
            let status = f.get("status").and_then(|v| v.as_str()).unwrap_or("modified");
            let additions = f.get("additions").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
            let deletions = f.get("deletions").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
            let changes = f.get("changes").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
            file_add_sum += additions;
            file_del_sum += deletions;
            file_total_sum += changes;
            let patch = f.get("patch").and_then(|v| v.as_str()).unwrap_or("");
            let trunc = patch.chars().count() > 4000;
            files_entries.push(format!(
                "{{\"filename\":{},\"status\":{},\"additions\":{},\"deletions\":{},\"changes\":{},\"patch\":{},\"truncated\":{}}}",
                esc(filename), esc(status), additions, deletions, changes,
                esc(&trunc_chars(patch, 4000)), if trunc { "true" } else { "false" }
            ));
        }
    }
    let stats = root.get("stats");
    let mut additions = stats.and_then(|s| s.get("additions")).and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
    let mut deletions = stats.and_then(|s| s.get("deletions")).and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
    let mut total = stats.and_then(|s| s.get("total")).and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
    if total == 0 && file_total_sum > 0 {
        additions = file_add_sum;
        deletions = file_del_sum;
        total = file_total_sum;
    }
    let html_url = root.get("html_url").and_then(|v| v.as_str()).map(|s| s.to_string()).unwrap_or_else(|| web_url.clone());
    let total_commits = root.get("total_commits").and_then(|v| v.as_f64()).map(|n| n as i64).unwrap_or(commit_count as i64);
    let body = format!(
        "{{\"local\":{},\"remote\":{},\"up_to_date\":false,\"error\":null,\"html_url\":{},\"total_commits\":{},\"stats\":{{\"additions\":{},\"deletions\":{},\"total\":{}}},\"commits\":[{}],\"files\":[{}]}}",
        esc(&local), esc(&remote), esc(&html_url), total_commits, additions, deletions, total,
        commits_entries.join(","), files_entries.join(",")
    );
    if let Ok(mut g) = CHANGES_CACHE.lock() { *g = Some((Instant::now(), cache_key, body.clone())); }
    body
}

pub fn update_running() -> bool {
    if let Ok(mut g) = UPDATE_CHILD.lock() {
        if let Some(child) = g.as_mut() {
            match child.try_wait() {
                Ok(Some(st)) => {
                    if let Ok(mut e) = UPDATE_EXIT.lock() { *e = Some(st.code().unwrap_or(-1)); }
                    if let Ok(mut f) = UPDATE_FINISHED.lock() { *f = Some(now_secs()); }
                    *g = None;
                    let _ = fs::remove_file(paths::update_pid_file());
                    invalidate_check_cache();
                    return false;
                }
                Ok(None) => return true,
                Err(_) => { *g = None; }
            }
        }
    }
    if let Some(pid) = read_pid_file(&paths::update_pid_file()) {
        if pid_alive(pid) && proc_cmdline_pub(pid).contains("update-llama") { return true; }
        let _ = fs::remove_file(paths::update_pid_file());
    }
    false
}

pub fn update_status_json() -> String {
    let running = update_running();
    let pid = if running {
        read_pid_file(&paths::update_pid_file()).map(|p| p.to_string()).unwrap_or_else(|| "null".into())
    } else { "null".into() };
    let exit_code = UPDATE_EXIT.lock().ok().and_then(|g| *g).map(|v| v.to_string()).unwrap_or_else(|| "null".into());
    let started = UPDATE_STARTED.lock().ok().and_then(|g| *g).map(|v| format!("{}", v)).unwrap_or_else(|| "null".into());
    let finished = UPDATE_FINISHED.lock().ok().and_then(|g| *g).map(|v| format!("{}", v)).unwrap_or_else(|| "null".into());
    format!(
        "{{\"running\":{},\"pid\":{},\"exit_code\":{},\"started_at\":{},\"finished_at\":{}}}",
        running, pid, exit_code, started, finished
    )
}

pub fn start_update() -> Result<String, String> {
    if update_running() { return Err("An update is already running".into()); }
    let script = paths::base_dir().join("update-llama.sh");
    if !script.is_file() { return Err(format!("Not found: {}", script.display())); }
    let _ = fs::create_dir_all(paths::logs_dir());
    let logf = OpenOptions::new().create(true).write(true).truncate(true).open(paths::update_log())
        .map_err(|e| format!("Cannot open update.log: {}", e))?;
    let logf2 = logf.try_clone().map_err(|e| e.to_string())?;
    let child = Command::new(&script)
        .stdin(Stdio::null())
        .stdout(Stdio::from(logf))
        .stderr(Stdio::from(logf2))
        .current_dir(paths::base_dir())
        .env("TERM", "dumb")
        .spawn()
        .map_err(|e| format!("Failed to start the update: {}", e))?;
    let pid = child.id();
    let _ = fs::write(paths::update_pid_file(), pid.to_string());
    if let Ok(mut g) = UPDATE_EXIT.lock() { *g = None; }
    if let Ok(mut g) = UPDATE_STARTED.lock() { *g = Some(now_secs()); }
    if let Ok(mut g) = UPDATE_FINISHED.lock() { *g = None; }
    if let Ok(mut g) = UPDATE_CHILD.lock() { *g = Some(child); }
    Ok(format!("{{\"ok\":true,\"pid\":{}}}", pid))
}
