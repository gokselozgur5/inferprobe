//! Per-span-name latency aggregation and ranking for execution traces.

/// Metric used to rank aggregated span-name groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupSortBy {
    Total,
    Count,
    Avg,
    Max,
}

impl GroupSortBy {
    /// Parses a sort key (`total`, `count`, `avg`, or `max`).
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "total" => Ok(Self::Total),
            "count" => Ok(Self::Count),
            "avg" => Ok(Self::Avg),
            "max" => Ok(Self::Max),
            _ => Err(format!(
                "invalid --sort-by value '{raw}' (expected total|count|avg|max)"
            )),
        }
    }

    /// Returns the canonical lowercase key for this sort mode.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Total => "total",
            Self::Count => "count",
            Self::Avg => "avg",
            Self::Max => "max",
        }
    }
}

/// Aggregated latency statistics for a single span name.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanGroupEntry {
    pub rank: usize,
    pub name: String,
    pub count: usize,
    pub total_ms: f64,
    pub avg_ms: f64,
    pub max_ms: f64,
    pub share_pct: f64,
}

/// Ranked per-span-name aggregation report across an execution trace.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupByReport {
    pub total_spans: usize,
    pub unique_span_names: usize,
    pub limit: usize,
    pub sort_by: GroupSortBy,
    pub total_duration_ms: f64,
    pub entries: Vec<SpanGroupEntry>,
}
