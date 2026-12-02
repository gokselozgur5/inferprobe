//! Per-span-name tail latency percentile breakdown for execution traces.

/// Per-span-name tail latency percentile summary.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanTailEntry {
    pub rank: usize,
    pub name: String,
    pub count: usize,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
}

/// Ranked per-span-name tail latency report across an execution trace.
#[derive(Debug, Clone, PartialEq)]
pub struct TailLatencyReport {
    pub total_spans: usize,
    pub unique_span_names: usize,
    pub limit: usize,
    pub entries: Vec<SpanTailEntry>,
}
