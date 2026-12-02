//! Span naming policy gate for forbidding matching name patterns.

/// Execution span whose name matched one or more forbidden patterns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameViolation {
    pub index: usize,
    pub name: String,
    pub stage: String,
    pub device: String,
    pub matched_patterns: Vec<String>,
}

/// Aggregated forbidden span-name policy evaluation report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckNamesReport {
    pub passed: bool,
    pub total_spans: usize,
    pub patterns: Vec<String>,
    pub violations: Vec<NameViolation>,
}
