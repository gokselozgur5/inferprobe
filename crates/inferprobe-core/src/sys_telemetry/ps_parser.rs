//! Pure parsers for POSIX `ps` CPU and process telemetry outputs.

fn parse_nonneg_f64(s: &str) -> Option<f64> {
    let v = s.trim().parse::<f64>().ok()?;
    v.is_finite().then_some(v).filter(|&x| x >= 0.0)
}

/// Parses `ps -A -o %cpu=` output into system-wide CPU utilization (0..=100%).
pub fn parse_ps_cpu_sum(content: &str, cores: usize) -> Option<f64> {
    let (mut sum, mut count) = (0.0f64, 0usize);
    for line in content.lines() {
        if let Some(v) = parse_nonneg_f64(line) {
            sum += v;
            count += 1;
        }
    }
    (count > 0).then(|| (sum / (cores.max(1) as f64)).clamp(0.0, 100.0))
}

/// Parses `ps -o rss=,%cpu=,comm=` output into `(rss_kb, cpu_pct, name)`.
pub fn parse_ps_proc_line(output: &str) -> Option<(u64, f64, String)> {
    let line = output.lines().find(|l| !l.trim().is_empty())?.trim();
    let (rss_s, rest) = line.split_once(char::is_whitespace)?;
    let rss_kb = rss_s.trim().parse::<u64>().ok()?;
    let (cpu_s, comm) = rest.trim_start().split_once(char::is_whitespace)?;
    let cpu_pct = parse_nonneg_f64(cpu_s)?;
    let base = comm.trim().rsplit('/').next().filter(|s| !s.is_empty());
    Some((rss_kb, cpu_pct, base.unwrap_or("unknown").to_string()))
}
