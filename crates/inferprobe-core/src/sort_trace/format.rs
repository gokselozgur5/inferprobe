//! JSON and human-readable text formatters for trace sorting reports.

use std::fmt::Write;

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

    /// Formats the sort summary and sorted spans as human-readable text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe sort-trace (spans={}, reordered={}, already_sorted={})\n",
            self.total_spans, self.reordered_count, self.was_already_sorted,
        );
        for (idx, span) in self.spans.iter().enumerate() {
            let _ = writeln!(
                out,
                "  #{} {} [stage={}, device={}, start={}us, duration={:.3}ms, rss={}kb]",
                idx + 1,
                span.name,
                span.stage,
                span.device,
                span.start_us,
                (span.duration_us as f64) / 1000.0,
                span.rss_kb,
            );
        }
        out
    }
}
