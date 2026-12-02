//! Deterministic execution trace slicing by microsecond `start_us` window.

mod format;
#[cfg(test)]
mod tests;

pub use format::format_sliced_spans_json;

use crate::trace::Span;

/// Inclusive `[start_us, end_us]` microsecond window bounds for slicing spans.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SlicePolicy {
    pub start_us: Option<u64>,
    pub end_us: Option<u64>,
}

/// Summary counts and preserved matching spans returned by [`slice_trace`].
#[derive(Debug, Clone, PartialEq)]
pub struct SliceTraceReport {
    pub total_spans: usize,
    pub matched_spans: usize,
    pub total_duration_ms: f64,
    pub start_us: Option<u64>,
    pub end_us: Option<u64>,
    pub spans: Vec<Span>,
}

/// Slices `spans` whose `start_us` falls within `[start_us.unwrap_or(0), end_us.unwrap_or(u64::MAX)]`.
pub fn slice_trace(spans: &[Span], policy: &SlicePolicy) -> Result<SliceTraceReport, String> {
    if policy.start_us.is_none() && policy.end_us.is_none() {
        return Err("slice-trace requires at least one bound (start_us or end_us)".into());
    }
    if let (Some(start), Some(end)) = (policy.start_us, policy.end_us) {
        if start > end {
            return Err(format!("start_us ({start}) must be <= end_us ({end})"));
        }
    }
    if spans.is_empty() {
        return Err("cannot slice trace: trace contains no spans".into());
    }
    let (lo, hi) = (
        policy.start_us.unwrap_or(0),
        policy.end_us.unwrap_or(u64::MAX),
    );
    let matched: Vec<Span> = spans
        .iter()
        .filter(|s| (lo..=hi).contains(&s.start_us))
        .cloned()
        .collect();
    let total_us: u128 = matched.iter().map(|s| u128::from(s.duration_us)).sum();
    Ok(SliceTraceReport {
        total_spans: spans.len(),
        matched_spans: matched.len(),
        total_duration_ms: (total_us as f64) / 1000.0,
        start_us: policy.start_us,
        end_us: policy.end_us,
        spans: matched,
    })
}
