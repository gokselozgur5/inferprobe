//! Span naming policy gate for forbidding matching name patterns.

mod format;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use crate::trace::Span;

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

/// Checks `spans` for any span name containing a forbidden pattern.
pub fn check_forbidden_names(
    spans: &[Span],
    patterns: &[String],
) -> Result<CheckNamesReport, String> {
    if spans.is_empty() {
        return Err("cannot check names: trace contains no spans".into());
    }
    if patterns.is_empty() {
        return Err("check-names requires at least one forbidden pattern".into());
    }
    if patterns.iter().any(|p| p.trim().is_empty()) {
        return Err("forbidden pattern must not be empty or whitespace-only".into());
    }
    let unique: BTreeSet<&str> = patterns.iter().map(String::as_str).collect();
    let violations: Vec<NameViolation> = spans
        .iter()
        .enumerate()
        .filter_map(|(index, span)| {
            let matched: Vec<String> = unique
                .iter()
                .filter(|p| span.name.contains(*p))
                .map(|p| (*p).to_string())
                .collect();
            (!matched.is_empty()).then(|| NameViolation {
                index,
                name: span.name.clone(),
                stage: span.stage.clone(),
                device: span.device.clone(),
                matched_patterns: matched,
            })
        })
        .collect();
    Ok(CheckNamesReport {
        passed: violations.is_empty(),
        total_spans: spans.len(),
        patterns: unique.into_iter().map(str::to_string).collect(),
        violations,
    })
}
