//! Deterministic execution trace span filtering by duration and name substring.

mod format;
#[cfg(test)]
mod tests;

pub use format::format_filtered_spans_json;

use crate::trace::Span;

/// Filter criteria for selecting spans by minimum duration and name substring.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct FilterPolicy {
    pub min_duration_ms: Option<f64>,
    pub name_contains: Option<String>,
}

/// Summary counts and preserved matching spans returned by [`filter_traces`].
#[derive(Debug, Clone, PartialEq)]
pub struct FilterTraceReport {
    pub total_spans: usize,
    pub matched_spans: usize,
    pub total_duration_ms: f64,
    pub min_duration_ms: Option<f64>,
    pub name_contains: Option<String>,
    pub spans: Vec<Span>,
}

/// Filters `spans` matching `policy`, preserving input span order and metadata.
pub fn filter_traces(spans: &[Span], policy: &FilterPolicy) -> Result<FilterTraceReport, String> {
    if policy.min_duration_ms.is_none() && policy.name_contains.is_none() {
        return Err("filter-trace requires at least one filter".into());
    }
    if let Some(ms) = policy
        .min_duration_ms
        .filter(|v| !v.is_finite() || *v < 0.0)
    {
        return Err(format!("min_duration_ms must be finite and >= 0, got {ms}"));
    }
    if policy.name_contains.as_deref().is_some_and(str::is_empty) {
        return Err("name_contains must not be empty".into());
    }
    let matched: Vec<Span> = spans
        .iter()
        .filter(|span| {
            let dur_ms = (span.duration_us as f64) / 1000.0;
            let dur_ok = policy.min_duration_ms.is_none_or(|min| dur_ms >= min);
            let name_ok = policy
                .name_contains
                .as_deref()
                .is_none_or(|sub| span.name.contains(sub));
            dur_ok && name_ok
        })
        .cloned()
        .collect();
    let total_us: u128 = matched.iter().map(|s| u128::from(s.duration_us)).sum();
    Ok(FilterTraceReport {
        total_spans: spans.len(),
        matched_spans: matched.len(),
        total_duration_ms: (total_us as f64) / 1000.0,
        min_duration_ms: policy.min_duration_ms,
        name_contains: policy.name_contains.clone(),
        spans: matched,
    })
}
