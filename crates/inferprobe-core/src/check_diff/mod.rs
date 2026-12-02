//! Per-span-name regression gating across baseline and candidate traces.

/// Matching span name whose candidate duration regressed beyond the threshold.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanRegression {
    pub name: String,
    pub baseline_ms: f64,
    pub candidate_ms: f64,
    pub delta_ms: f64,
    pub regression_pct: f64,
    pub baseline_count: usize,
    pub candidate_count: usize,
}

/// Aggregated per-span-name regression gate report across two traces.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckDiffReport {
    pub passed: bool,
    pub max_regression_pct: f64,
    pub baseline_spans: usize,
    pub candidate_spans: usize,
    pub compared_names: usize,
    pub regressions: Vec<SpanRegression>,
}
