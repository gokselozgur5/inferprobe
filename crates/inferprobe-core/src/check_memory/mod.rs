//! Trace memory growth and peak RSS gating for leak detection.

mod format;
#[cfg(test)]
mod tests;

use crate::trace::Span;

/// Aggregated RSS memory profile and threshold evaluation across a trace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryCheckReport {
    pub passed: bool,
    pub total_spans: usize,
    pub measured_spans: usize,
    pub initial_rss_kb: u64,
    pub peak_rss_kb: u64,
    pub final_rss_kb: u64,
    /// Net retained RSS growth (`final_rss_kb.saturating_sub(initial_rss_kb)`).
    pub growth_kb: u64,
    pub max_rss_kb: Option<u64>,
    pub max_growth_kb: Option<u64>,
    pub violations: Vec<String>,
}

/// Evaluates peak RSS and net retained RSS growth across non-zero `rss_kb` spans.
///
/// Spans with `rss_kb > 0` are ordered by `(start_us, original_index)` to compute
/// `initial_rss_kb`, `final_rss_kb`, `peak_rss_kb`, and
/// `growth_kb = final_rss_kb.saturating_sub(initial_rss_kb)`.
pub fn analyze_memory_growth(
    spans: &[Span],
    max_rss_kb: Option<u64>,
    max_growth_kb: Option<u64>,
) -> Result<MemoryCheckReport, String> {
    if max_rss_kb.is_none() && max_growth_kb.is_none() {
        return Err("check-memory requires at least one threshold".into());
    }
    let mut measured: Vec<(u64, usize, u64)> = spans
        .iter()
        .enumerate()
        .filter(|(_, s)| s.rss_kb > 0)
        .map(|(idx, s)| (s.start_us, idx, s.rss_kb))
        .collect();
    if measured.is_empty() {
        return Err("cannot check memory: trace contains no spans with non-zero rss_kb".into());
    }
    measured.sort_by_key(|&(start_us, idx, _)| (start_us, idx));
    let initial_rss_kb = measured[0].2;
    let final_rss_kb = measured[measured.len() - 1].2;
    let peak_rss_kb = measured.iter().map(|&(_, _, rss)| rss).max().unwrap_or(0);
    let growth_kb = final_rss_kb.saturating_sub(initial_rss_kb);
    let mut violations = Vec::new();
    if let Some(limit) = max_rss_kb.filter(|&l| peak_rss_kb > l) {
        violations.push(format!("peak_rss_kb {peak_rss_kb}KB > {limit}KB"));
    }
    if let Some(limit) = max_growth_kb.filter(|&l| growth_kb > l) {
        violations.push(format!("growth_kb {growth_kb}KB > {limit}KB"));
    }
    Ok(MemoryCheckReport {
        passed: violations.is_empty(),
        total_spans: spans.len(),
        measured_spans: measured.len(),
        initial_rss_kb,
        peak_rss_kb,
        final_rss_kb,
        growth_kb,
        max_rss_kb,
        max_growth_kb,
        violations,
    })
}
