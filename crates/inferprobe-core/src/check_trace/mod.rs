//! Per-span latency and memory outlier gating for execution traces.

/// Execution span exceeding at least one configured latency or RSS threshold.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanViolation {
    pub index: usize,
    pub name: String,
    pub stage: String,
    pub device: String,
    pub duration_ms: f64,
    pub rss_kb: u64,
    pub reasons: Vec<String>,
}

/// Aggregated per-span outlier gate report across an execution trace.
#[derive(Debug, Clone, PartialEq)]
pub struct TraceCheckReport {
    pub passed: bool,
    pub total_spans: usize,
    pub max_span_ms: Option<f64>,
    pub max_rss_mb: Option<f64>,
    pub violations: Vec<SpanViolation>,
}
