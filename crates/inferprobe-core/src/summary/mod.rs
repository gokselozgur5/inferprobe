//! Unified trace overview metrics across latency, memory, and bottleneck spans.

mod format;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use crate::histogram::percentile;
use crate::trace::Span;

/// Aggregated overview of span counts, latency percentiles, memory peak, and slowest span.
#[derive(Debug, Clone, PartialEq)]
pub struct TraceSummaryReport {
    pub span_count: usize,
    pub unique_names: usize,
    pub total_duration_ms: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub peak_rss_kb: Option<u64>,
    pub slowest_span_name: String,
    pub slowest_duration_ms: f64,
}

/// Computes a unified [`TraceSummaryReport`] across all `spans` in an execution trace.
pub fn summarize_trace(spans: &[Span]) -> Result<TraceSummaryReport, String> {
    if spans.is_empty() {
        return Err("cannot summarize trace: trace contains no spans".into());
    }
    let mut names = BTreeSet::new();
    let mut durations_ms = Vec::with_capacity(spans.len());
    let mut total_us = 0u128;
    for s in spans {
        names.insert(s.name.as_str());
        durations_ms.push((s.duration_us as f64) / 1000.0);
        total_us += u128::from(s.duration_us);
    }
    durations_ms.sort_by(f64::total_cmp);
    let slowest = spans
        .iter()
        .max_by(|a, b| {
            a.duration_us
                .cmp(&b.duration_us)
                .then_with(|| b.name.cmp(&a.name))
        })
        .expect("non-empty spans");
    Ok(TraceSummaryReport {
        span_count: spans.len(),
        unique_names: names.len(),
        total_duration_ms: (total_us as f64) / 1000.0,
        p50_ms: percentile(&durations_ms, 50.0),
        p95_ms: percentile(&durations_ms, 95.0),
        p99_ms: percentile(&durations_ms, 99.0),
        peak_rss_kb: spans
            .iter()
            .filter(|s| s.rss_kb > 0)
            .map(|s| s.rss_kb)
            .max(),
        slowest_span_name: slowest.name.clone(),
        slowest_duration_ms: (slowest.duration_us as f64) / 1000.0,
    })
}
