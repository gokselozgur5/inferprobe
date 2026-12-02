//! Wall-clock span, total execution time, and concurrency factor analysis.

mod format;
#[cfg(test)]
mod tests;

use crate::trace::Span;

/// Aggregated timeline and concurrency metrics across an execution trace.
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineReport {
    pub span_count: usize,
    pub min_start_us: u64,
    pub max_end_us: u64,
    pub wall_clock_ms: f64,
    pub total_span_ms: f64,
    pub concurrency_factor: f64,
}

/// Computes a [`TimelineReport`] across all `spans` in an execution trace.
pub fn analyze_timeline(spans: &[Span]) -> Result<TimelineReport, String> {
    if spans.is_empty() {
        return Err("cannot analyze timeline: trace contains no spans".into());
    }
    let mut min_start_us = u64::MAX;
    let mut max_end_us = 0u64;
    let mut total_us = 0u128;
    for span in spans {
        min_start_us = min_start_us.min(span.start_us);
        max_end_us = max_end_us.max(span.start_us.saturating_add(span.duration_us));
        total_us += u128::from(span.duration_us);
    }
    let wall_clock_ms = (max_end_us.saturating_sub(min_start_us) as f64) / 1000.0;
    let total_span_ms = (total_us as f64) / 1000.0;
    let concurrency_factor = if wall_clock_ms > 0.0 {
        total_span_ms / wall_clock_ms
    } else {
        0.0
    };
    Ok(TimelineReport {
        span_count: spans.len(),
        min_start_us,
        max_end_us,
        wall_clock_ms,
        total_span_ms,
        concurrency_factor,
    })
}
