use std::io::{self, BufRead, Write};
fn main() {
    let url = std::env::args().nth(1).unwrap_or_default();
    let mut pairs = Vec::new();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        if let Some((k, v)) = line.trim().split_once('=') {
            pairs.push(format!("\"{}\":\"{}\"", k.trim(), v.trim()));
        }
    }
    let out = format!("{{\"url\":\"{}\",\"tls\":{{{}}}}}\n", url, pairs.join(","));
    let _ = io::stdout().write_all(out.as_bytes());
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
