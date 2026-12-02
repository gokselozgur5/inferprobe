//! Pure parsers for Linux `/proc` system telemetry files.

/// Parses `/proc/stat` first `cpu ` line into `(total_ticks, idle_ticks)`.
pub fn parse_proc_stat_cpu(content: &str) -> Option<(u64, u64)> {
    let line = content.lines().find(|l| l.starts_with("cpu "))?;
    let vals: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    if vals.len() < 4 {
        return None;
    }
    let total: u64 = vals.iter().copied().sum();
    let idle = vals[3].saturating_add(vals.get(4).copied().unwrap_or(0));
    Some((total, idle))
}

/// Parses `/proc/meminfo` into `(used_mb, total_mb)`.
pub fn parse_proc_meminfo(content: &str) -> Option<(u64, u64)> {
    let (mut total_kb, mut avail_kb, mut free_kb) = (None, None, None);
    for line in content.lines() {
        let mut p = line.split_whitespace();
        match (p.next(), p.next().and_then(|s| s.parse::<u64>().ok())) {
            (Some("MemTotal:"), Some(v)) => total_kb = Some(v),
            (Some("MemAvailable:"), Some(v)) => avail_kb = Some(v),
            (Some("MemFree:"), Some(v)) => free_kb = Some(v),
            _ => {}
        }
    }
    let total = total_kb?;
    let avail = avail_kb.or(free_kb)?;
    Some((total.saturating_sub(avail) / 1024, total / 1024))
}

/// Parses `/proc/loadavg` 1-minute load average.
pub fn parse_proc_loadavg(content: &str) -> Option<f64> {
    let val = content.split_whitespace().next()?.parse::<f64>().ok()?;
    val.is_finite().then_some(val).filter(|&v| v >= 0.0)
}
