//! Schema and invariant validation for execution traces.

/// Schema and span invariant validation summary for an execution trace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidateReport {
    pub valid: bool,
    pub span_count: usize,
    pub unique_names: usize,
    pub error: Option<String>,
}
