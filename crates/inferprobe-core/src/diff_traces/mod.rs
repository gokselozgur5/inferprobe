//! Per-span latency diffing and regression ranking across two execution traces.

/// Per-span-name latency delta between baseline and candidate traces.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanDiffEntry {
    pub rank: usize,
    pub name: String,
    pub baseline_ms: f64,
    pub candidate_ms: f64,
    pub delta_ms: f64,
    pub delta_pct: Option<f64>,
    pub baseline_count: usize,
    pub candidate_count: usize,
}

/// Aggregated per-span latency diff report between baseline and candidate traces.
#[derive(Debug, Clone, PartialEq)]
pub struct TraceDiffReport {
    pub baseline_spans: usize,
    pub candidate_spans: usize,
    pub unique_span_names: usize,
    pub limit: usize,
    pub baseline_total_ms: f64,
    pub candidate_total_ms: f64,
    pub total_delta_ms: f64,
    pub total_delta_pct: Option<f64>,
    pub entries: Vec<SpanDiffEntry>,
}
