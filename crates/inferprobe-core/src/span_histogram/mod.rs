//! Per-span-name latency percentiles and histogram distribution for execution traces.

mod format;
#[cfg(test)]
mod tests;

use crate::stats::{build_histogram_buckets_with_bins, compute_latency_stats, HistogramBucket};
use crate::trace::Span;

/// Latency percentile summary and histogram buckets for spans matching one name.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanHistogramReport {
    pub name: String,
    pub count: usize,
    pub min_ms: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
    pub buckets: Vec<HistogramBucket>,
}

/// Computes latency percentiles and `bins` histogram buckets for spans matching `name`.
pub fn span_histogram(
    spans: &[Span],
    name: &str,
    bins: usize,
) -> Result<SpanHistogramReport, String> {
    if spans.is_empty() {
        return Err("cannot compute span histogram: trace contains no spans".into());
    }
    if name.trim().is_empty() {
        return Err("span name must not be empty".into());
    }
    if bins == 0 {
        return Err("span-histogram bins must be >= 1, got 0".into());
    }
    let durations_ms: Vec<f64> = spans
        .iter()
        .filter(|s| s.name == name)
        .map(|s| (s.duration_us as f64) / 1000.0)
        .collect();
    if durations_ms.is_empty() {
        return Err(format!("no spans found matching name '{name}'"));
    }
    let stats = compute_latency_stats(&durations_ms)?;
    let buckets = build_histogram_buckets_with_bins(&durations_ms, bins)?;
    Ok(SpanHistogramReport {
        name: name.to_string(),
        count: stats.count,
        min_ms: stats.min_ms,
        p50_ms: stats.p50_ms,
        p95_ms: stats.p95_ms,
        p99_ms: stats.p99_ms,
        max_ms: stats.max_ms,
        buckets,
    })
}
