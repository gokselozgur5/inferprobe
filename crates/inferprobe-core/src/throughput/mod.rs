//! Trace throughput (`ops/sec`) analysis and minimum floor gating.

mod format;
#[cfg(test)]
mod tests;

use crate::trace::Span;

/// Aggregated trace throughput metrics and optional minimum floor gate result.
#[derive(Debug, Clone, PartialEq)]
pub struct ThroughputReport {
    pub passed: bool,
    pub span_count: usize,
    pub wall_clock_ms: f64,
    pub ops_per_sec: f64,
    pub min_ops_per_sec: Option<f64>,
}

/// Computes trace wall-clock duration and throughput in spans per second (`ops/sec`).
///
/// Rejects negative or non-finite thresholds, empty traces, and zero wall-clock windows.
pub fn analyze_throughput(
    spans: &[Span],
    min_ops_per_sec: Option<f64>,
) -> Result<ThroughputReport, String> {
    if let Some(v) = min_ops_per_sec.filter(|v| !v.is_finite() || *v < 0.0) {
        return Err(format!("min_ops_per_sec must be finite and >= 0, got {v}"));
    }
    let min_ops_per_sec = min_ops_per_sec.map(|v| if v == 0.0 { 0.0 } else { v });
    if spans.is_empty() {
        return Err("cannot analyze throughput: trace contains no spans".into());
    }
    let (mut min_start_us, mut max_end_us) = (u64::MAX, 0u64);
    for span in spans {
        min_start_us = min_start_us.min(span.start_us);
        max_end_us = max_end_us.max(span.start_us.saturating_add(span.duration_us));
    }
    let wall_clock_us = max_end_us.saturating_sub(min_start_us);
    if wall_clock_us == 0 {
        return Err("cannot analyze throughput: wall-clock duration must be > 0".into());
    }
    let wall_clock_ms = (wall_clock_us as f64) / 1000.0;
    let ops_per_sec = (spans.len() as f64) / (wall_clock_ms / 1000.0);
    Ok(ThroughputReport {
        passed: min_ops_per_sec.is_none_or(|min| ops_per_sec >= min),
        span_count: spans.len(),
        wall_clock_ms,
        ops_per_sec,
        min_ops_per_sec,
    })
}
