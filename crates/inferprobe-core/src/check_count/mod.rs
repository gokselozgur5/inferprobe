//! Trace span-count bounds gating (`--min` and `--max`).

mod format;
#[cfg(test)]
mod tests;

use crate::trace::Span;

/// Aggregated span-count bounds gate report across an execution trace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckCountReport {
    pub passed: bool,
    pub span_count: usize,
    pub min_count: Option<usize>,
    pub max_count: Option<usize>,
}

/// Checks that `spans.len()` falls within optional inclusive `min_count` and `max_count` bounds.
pub fn check_span_count(
    spans: &[Span],
    min_count: Option<usize>,
    max_count: Option<usize>,
) -> Result<CheckCountReport, String> {
    if min_count.is_none() && max_count.is_none() {
        return Err("check-count requires at least one bound (min or max)".into());
    }
    if min_count == Some(0) {
        return Err("min_count must be >= 1, got 0".into());
    }
    if max_count == Some(0) {
        return Err("max_count must be >= 1, got 0".into());
    }
    if let Some((min, max)) = min_count.zip(max_count).filter(|(lo, hi)| lo > hi) {
        return Err(format!("min_count ({min}) must be <= max_count ({max})"));
    }
    if spans.is_empty() {
        return Err("cannot check count: trace contains no spans".into());
    }
    let span_count = spans.len();
    let passed = min_count.is_none_or(|min| span_count >= min)
        && max_count.is_none_or(|max| span_count <= max);
    Ok(CheckCountReport {
        passed,
        span_count,
        min_count,
        max_count,
    })
}
