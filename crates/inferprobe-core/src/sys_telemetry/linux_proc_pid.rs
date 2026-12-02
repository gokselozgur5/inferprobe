//! Pure parsers for Linux `/proc/<pid>/status` and `/proc/<pid>/stat`.

/// Parsed process metadata `(name, rss_kb, threads)` from `/proc/<pid>/status`.
pub fn parse_proc_status(content: &str) -> (Option<String>, Option<u64>, Option<u32>) {
    let (mut name, mut rss_kb, mut threads) = (None, None, None);
    for line in content.lines() {
        let Some((key, val)) = line.split_once(':') else {
            continue;
        };
        let v = val.trim();
        match key.trim() {
            "Name" if !v.is_empty() => name = Some(v.to_string()),
            "VmRSS" => rss_kb = v.split_whitespace().next().and_then(|s| s.parse().ok()),
            "Threads" => threads = v.split_whitespace().next().and_then(|s| s.parse().ok()),
            _ => {}
        }
    }
    (name, rss_kb, threads)
}

/// Parses `utime + stime` CPU ticks from `/proc/<pid>/stat`.
pub fn parse_proc_stat_ticks(content: &str) -> Option<u64> {
    let rparen = content.rfind(')')?;
    let fields: Vec<&str> = content[rparen + 1..].split_whitespace().collect();
    let utime = fields.get(11)?.parse::<u64>().ok()?;
    let stime = fields.get(12)?.parse::<u64>().ok()?;
    Some(utime.saturating_add(stime))
}
