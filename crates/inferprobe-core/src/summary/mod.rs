//! Unified trace overview metrics across latency, memory, and bottleneck spans.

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
