//! Slowest-span ranking and bottleneck analysis for execution traces.

/// Ranked execution span entry sorted by descending latency.
#[derive(Debug, Clone, PartialEq)]
pub struct TopSpanEntry {
    pub rank: usize,
    pub index: usize,
    pub name: String,
    pub stage: String,
    pub device: String,
    pub duration_ms: f64,
    pub share_pct: f64,
    pub rss_kb: Option<u64>,
}

/// Aggregated slowest-span bottleneck report across an execution trace.
#[derive(Debug, Clone, PartialEq)]
pub struct TopSpansReport {
    pub total_spans: usize,
    pub limit: usize,
    pub total_duration_ms: f64,
    pub entries: Vec<TopSpanEntry>,
}
