//! JSON and human-readable text formatters for trace sorting reports.

use super::SortTraceReport;
use crate::trace::Span;

/// Serializes sorted spans into a compact JSON array string.
pub fn format_sorted_spans_json(spans: &[Span]) -> String {
    let items: Vec<String> = spans.iter().map(Span::to_json).collect();
    format!("[{}]", items.join(","))
}

impl SortTraceReport {
    /// Serializes the sort report and sorted spans into a single-line JSON string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"total_spans\":{},\"reordered_count\":{},\"was_already_sorted\":{},\"spans\":{}}}",
            self.total_spans,
            self.reordered_count,
            self.was_already_sorted,
            format_sorted_spans_json(&self.spans),
        )
    }
}
