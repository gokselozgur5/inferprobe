//! Pure parsers for macOS `vm_stat` and `sysctl` outputs.

/// Parses `vm_stat` output into active + wired + compressed memory in MB.
pub fn parse_vm_stat_used_mb(content: &str) -> Option<u64> {
    let first = content.lines().next()?;
    let ps_str = first
        .split("page size of ")
        .nth(1)?
        .split_whitespace()
        .next()?;
    let page_sz = ps_str.parse::<u64>().ok()?;
    let (mut pages, mut found) = (0u64, false);
    for line in content.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let active = matches!(
            k.trim(),
            "Pages active" | "Pages wired down" | "Pages occupied by compressor"
        );
        if active {
            if let Ok(n) = v.trim().trim_end_matches('.').parse::<u64>() {
                pages = pages.saturating_add(n);
                found = true;
            }
        }
    }
    found.then(|| pages.saturating_mul(page_sz) / (1024 * 1024))
}

/// Parses `sysctl -n vm.loadavg` output (`{ 4.25 3.56 4.10 }`) into 1m load.
pub fn parse_sysctl_loadavg(content: &str) -> Option<f64> {
    let inner = content.trim().trim_matches(|c| c == '{' || c == '}');
    let val = inner.split_whitespace().next()?.parse::<f64>().ok()?;
    val.is_finite().then_some(val).filter(|&v| v >= 0.0)
}
