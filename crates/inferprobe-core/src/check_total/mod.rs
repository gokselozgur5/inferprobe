//! Cumulative and wall-clock total trace duration gating.

mod format;
#[cfg(test)]
mod tests;

use crate::timeline::analyze_timeline;
use crate::trace::Span;

/// Aggregated total-duration gate report across an execution trace.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckTotalReport {
    pub passed: bool,
    pub span_count: usize,
    pub total_duration_ms: f64,
    pub wall_clock_ms: f64,
    pub max_total_ms: f64,
}

/// Checks that cumulative span duration in `spans` is `<= max_total_ms`.
pub fn check_total_duration(spans: &[Span], max_total_ms: f64) -> Result<CheckTotalReport, String> {
    if !max_total_ms.is_finite() || max_total_ms < 0.0 {
        return Err(format!(
            "max_total_ms must be finite and >= 0, got {max_total_ms}"
        ));
    }
    let max_total_ms = if max_total_ms == 0.0 {
        0.0
    } else {
        max_total_ms
    };
    if spans.is_empty() {
        return Err("cannot check total duration: trace contains no spans".into());
    }
    let tl = analyze_timeline(spans)?;
    Ok(CheckTotalReport {
        passed: tl.total_span_ms <= max_total_ms,
        span_count: tl.span_count,
        total_duration_ms: tl.total_span_ms,
        wall_clock_ms: tl.wall_clock_ms,
        max_total_ms,
    })
}
