//! Monotonic timestamp order gate for execution traces.

mod format;
#[cfg(test)]
mod tests;

use crate::trace::Span;

/// Span whose `start_us` decreased relative to the preceding span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderViolation {
    pub index: usize,
    pub name: String,
    pub start_us: u64,
    pub prev_start_us: u64,
}

/// Aggregated monotonic timestamp order report across an execution trace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckOrderReport {
    pub passed: bool,
    pub total_spans: usize,
    pub violation_count: usize,
    pub violations: Vec<OrderViolation>,
}

/// Verifies `spans[i].start_us >= spans[i - 1].start_us` sequentially.
pub fn check_monotonic_order(spans: &[Span]) -> Result<CheckOrderReport, String> {
    if spans.is_empty() {
        return Err("cannot check order: trace contains no spans".into());
    }
    let violations: Vec<OrderViolation> = spans
        .windows(2)
        .enumerate()
        .filter(|&(_, w)| w[1].start_us < w[0].start_us)
        .map(|(i, w)| OrderViolation {
            index: i + 1,
            name: w[1].name.clone(),
            start_us: w[1].start_us,
            prev_start_us: w[0].start_us,
        })
        .collect();
    let violation_count = violations.len();
    Ok(CheckOrderReport {
        passed: violations.is_empty(),
        total_spans: spans.len(),
        violation_count,
        violations,
    })
}
