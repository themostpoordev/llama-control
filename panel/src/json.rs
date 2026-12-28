//! Minimal JSON parser (input) and string escaping helpers.
//! The panel only needs to parse configs, GitHub API responses and small settings.

#[derive(Clone, Debug)]
pub enum J {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    pub fn get(&self, key: &str) -> Option<&J> {
        if let J::Obj(items) = self {
            items.iter().find(|(k, _)| k == key).map(|(_, v)| v)
        } else {
            None
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            J::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            J::Num(n) => Some(*n),
            J::Str(s) => s.parse::<f64>().ok(),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            J::Bool(b) => Some(*b),
            J::Num(n) => Some(*n != 0.0),
            J::Str(s) => {
                let s = s.trim().to_lowercase();
                match s.as_str() {
                    "1" | "true" | "yes" | "on" => Some(true),
                    "0" | "false" | "no" | "off" => Some(false),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
    depth: usize,
}

const MAX_DEPTH: usize = 64;

impl<'a> Parser<'a> {
    fn new(s: &'a [u8]) -> Self { Parser { b: s, i: 0, depth: 0 } }
    fn skip_ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }
    fn parse(&mut self) -> Option<J> {
        self.skip_ws();
        if self.i >= self.b.len() { return None; }
        match self.b[self.i] {
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b'"' => self.parse_str().map(J::Str),
            b't' => { if self.b[self.i..].starts_with(b"true") { self.i += 4; Some(J::Bool(true)) } else { None } }
            b'f' => { if self.b[self.i..].starts_with(b"false") { self.i += 5; Some(J::Bool(false)) } else { None } }
            b'n' => { if self.b[self.i..].starts_with(b"null") { self.i += 4; Some(J::Null) } else { None } }
            b'-' | b'0'..=b'9' => self.parse_num(),
            _ => None,
        }
    }
    fn parse_obj(&mut self) -> Option<J> {
        if self.depth >= MAX_DEPTH { return None; }
        self.depth += 1;
        self.i += 1;
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            if self.i >= self.b.len() { return None; }
            if self.b[self.i] == b'}' { self.i += 1; break; }
            let key = self.parse_str()?;
            self.skip_ws();
            if self.i >= self.b.len() || self.b[self.i] != b':' { return None; }
            self.i += 1;
            let val = self.parse()?;
            items.push((key, val));
            self.skip_ws();
            if self.i < self.b.len() && self.b[self.i] == b',' { self.i += 1; continue; }
            if self.i < self.b.len() && self.b[self.i] == b'}' { self.i += 1; break; }
            return None;
        }
        self.depth -= 1;
        Some(J::Obj(items))
    }
    fn parse_arr(&mut self) -> Option<J> {
        if self.depth >= MAX_DEPTH { return None; }
        self.depth += 1;
        self.i += 1;
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            if self.i >= self.b.len() { return None; }
            if self.b[self.i] == b']' { self.i += 1; break; }
            let val = self.parse()?;
            items.push(val);
            self.skip_ws();
            if self.i < self.b.len() && self.b[self.i] == b',' { self.i += 1; continue; }
            if self.i < self.b.len() && self.b[self.i] == b']' { self.i += 1; break; }
            return None;
        }
        self.depth -= 1;
        Some(J::Arr(items))
    }
    fn parse_str(&mut self) -> Option<String> {
        if self.i >= self.b.len() || self.b[self.i] != b'"' { return None; }
        self.i += 1;
        let mut out = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            if c == b'"' { self.i += 1; return Some(out); }
            if c == b'\\' {
                self.i += 1;
                if self.i >= self.b.len() { return None; }
                match self.b[self.i] {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000c}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        if self.i + 4 >= self.b.len() { return None; }
                        let hex = std::str::from_utf8(&self.b[self.i + 1..self.i + 5]).ok()?;
                        let code = u32::from_str_radix(hex, 16).ok()?;
                        if let Some(ch) = char::from_u32(code) { out.push(ch); }
                        self.i += 4;
                    }
                    _ => out.push('?'),
                }
                self.i += 1;
                continue;
            }
            match std::str::from_utf8(&self.b[self.i..]) {
                Ok(rest) => match rest.chars().next() {
                    Some(ch) => { out.push(ch); self.i += ch.len_utf8(); }
                    None => return None,
                },
                Err(e) => {
                    out.push('?');
                    self.i += 1;
                    let _ = e;
                }
            }
        }
        None
    }
    fn parse_num(&mut self) -> Option<J> {
        let start = self.i;
        if self.i < self.b.len() && self.b[self.i] == b'-' { self.i += 1; }
        while self.i < self.b.len() && self.b[self.i].is_ascii_digit() { self.i += 1; }
        if self.i < self.b.len() && self.b[self.i] == b'.' {
            self.i += 1;
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() { self.i += 1; }
        }
        if self.i < self.b.len() && (self.b[self.i] == b'e' || self.b[self.i] == b'E') {
            self.i += 1;
            if self.i < self.b.len() && (self.b[self.i] == b'+' || self.b[self.i] == b'-') { self.i += 1; }
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() { self.i += 1; }
        }
        let s = std::str::from_utf8(&self.b[start..self.i]).ok()?;
        s.parse::<f64>().ok().map(J::Num)
    }
}

pub fn parse_json(s: &str) -> Option<J> {
    Parser::new(s.as_bytes()).parse()
}

/// Escape a string as a JSON string literal (including quotes).
pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Truncate to `max` chars and append a marker.
pub fn trunc_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() } else {
        let mut out: String = s.chars().take(max).collect();
        out.push_str("\n... (truncated)");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_json() {
        let v = parse_json(r#"{"a":[1,true,null,"x\\n"],"b":{"c":2.5}}"#).unwrap();
        assert_eq!(v.get("a").unwrap().as_f64(), None);
        assert_eq!(v.get("b").unwrap().get("c").unwrap().as_f64(), Some(2.5));
    }

    #[test]
    fn escapes_control_chars() {
        assert_eq!(esc("a\nb\"c"), "\"a\\nb\\\"c\"");
    }

    #[test]
    fn rejects_deep_nesting() {
        let deep = format!("{}1{}", "[".repeat(MAX_DEPTH + 2), "]".repeat(MAX_DEPTH + 2));
        assert!(parse_json(&deep).is_none());
        assert!(parse_json("[[[]]]").is_some());
    }
}
