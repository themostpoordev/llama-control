//! Server/update log tailing and ANSI cleanup.
use std::convert::TryFrom;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};

use crate::json::esc;
use crate::paths;

fn strip_ansi(s: &str) -> String {
    let b = s.as_bytes();
    let mut res = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == 0x1b && i + 1 < b.len() && b[i + 1] == b'[' {
            i += 2;
            while i < b.len() && !(b[i] as char).is_ascii_alphabetic() { i += 1; }
            if i < b.len() { i += 1; }
        } else if let Some(ch) = s[i..].chars().next() {
            res.push(ch);
            i += ch.len_utf8();
        } else {
            i += 1;
        }
    }
    res
}

/// Read a log tail. `offset == None` returns the last 64 KiB; otherwise reads
/// from `offset` (resetting to 0 if the file was truncated/rotated).
pub fn read_log_json(name: &str, offset: Option<u64>) -> String {
    let path = if name == "update" { paths::update_log() } else { paths::server_log() };
    let meta = match fs::metadata(&path) {
        Ok(m) => m,
        Err(_) => return "{\"text\":\"\",\"offset\":0,\"size\":0}".into(),
    };
    let size = meta.len();
    if let Some(o) = offset {
        if o == size {
            return format!("{{\"text\":\"\",\"offset\":{},\"size\":{}}}", size, size);
        }
    }
    let start = match offset {
        None => size.saturating_sub(64 * 1024),
        Some(o) if o <= size => o,
        Some(_) => 0,
    };
    let mut f = match File::open(&path) {
        Ok(f) => f,
        Err(_) => return "{\"text\":\"\",\"offset\":0,\"size\":0}".into(),
    };
    let _ = f.seek(SeekFrom::Start(start));
    let max = 512 * 1024u64;
    let to_read = usize::try_from(size.saturating_sub(start).min(max)).unwrap_or(0);
    let mut buf = vec![0u8; to_read];
    let mut n = 0usize;
    while n < to_read {
        match f.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
    let raw = &buf[..n];
    let text = if raw.contains(&0x1bu8) {
        strip_ansi(&String::from_utf8_lossy(raw))
    } else {
        String::from_utf8_lossy(raw).into_owned()
    };
    format!("{{\"text\":{},\"offset\":{},\"size\":{}}}", esc(&text), start.saturating_add(n as u64), size)
}
