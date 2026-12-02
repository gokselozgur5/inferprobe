//! Idle-stall threshold gating across merged execution trace intervals.

mod format;
#[cfg(test)]
mod tests;

use crate::idle_gaps::{find_idle_gaps, IdleGap};
use crate::trace::Span;

/// Aggregated idle-gap ceiling gate report across an execution trace.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckGapReport {
    pub passed: bool,
    pub total_spans: usize,
    pub gap_count: usize,
    pub max_gap_ms: f64,
    pub max_observed_gap_ms: f64,
    pub exceeding_gap_count: usize,
    pub exceeding_gaps: Vec<IdleGap>,
}

/// Checks that every merged idle gap in `spans` is `<= max_gap_ms`.
pub fn check_max_idle_gap(spans: &[Span], max_gap_ms: f64) -> Result<CheckGapReport, String> {
    if !max_gap_ms.is_finite() || max_gap_ms < 0.0 {
        return Err(format!(
            "max_gap_ms must be finite and >= 0, got {max_gap_ms}"
        ));
    }
    let max_gap_ms = if max_gap_ms == 0.0 { 0.0 } else { max_gap_ms };
    let idle = find_idle_gaps(spans, 0.0, usize::MAX)?;
    let max_observed_gap_ms = idle.gaps.first().map_or(0.0, |g| g.gap_ms);
    let exceeding_gaps: Vec<IdleGap> = idle
        .gaps
        .into_iter()
        .filter(|g| g.gap_ms > max_gap_ms)
        .collect();
    let exceeding_gap_count = exceeding_gaps.len();
    Ok(CheckGapReport {
        passed: max_observed_gap_ms <= max_gap_ms,
        total_spans: idle.total_spans,
        gap_count: idle.gap_count,
        max_gap_ms,
        max_observed_gap_ms,
        exceeding_gap_count,
        exceeding_gaps,
    })
}
