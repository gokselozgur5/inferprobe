//! Schema and invariant validation for execution traces.

mod format;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use crate::ndjson::parse_trace_json_or_ndjson;
use crate::trace::Span;

/// Schema and span invariant validation summary for an execution trace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidateReport {
    pub valid: bool,
    pub span_count: usize,
    pub unique_names: usize,
    pub error: Option<String>,
}

fn empty_fail(msg: impl Into<String>) -> ValidateReport {
    ValidateReport {
        valid: false,
        span_count: 0,
        unique_names: 0,
        error: Some(msg.into()),
    }
}

fn is_valid_duration_ms(duration_ms: f64) -> bool {
    duration_ms.is_finite() && duration_ms >= 0.0
}

fn validate_spans(spans: &[Span]) -> ValidateReport {
    if spans.is_empty() {
        return empty_fail("trace contains no spans");
    }
    let (mut names, mut first_error) = (BTreeSet::new(), None);
    for (idx, span) in spans.iter().enumerate() {
        if span.name.trim().is_empty() {
            first_error.get_or_insert_with(|| format!("span #{idx} has empty name"));
        } else {
            names.insert(span.name.as_str());
        }
        if !is_valid_duration_ms((span.duration_us as f64) / 1000.0) {
            first_error.get_or_insert_with(|| format!("span #{idx} has invalid duration_ms"));
        }
    }
    ValidateReport {
        valid: first_error.is_none(),
        span_count: spans.len(),
        unique_names: names.len(),
        error: first_error,
    }
}

/// Parses `raw` via [`parse_trace_json_or_ndjson`] and validates span invariants.
pub fn validate_trace(raw: &str) -> ValidateReport {
    match parse_trace_json_or_ndjson(raw) {
        Ok(session) => validate_spans(session.spans()),
        Err(err) => empty_fail(err),
    }
}
