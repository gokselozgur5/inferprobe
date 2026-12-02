//! JSON and human-readable text formatters for span prefix rename reports.

use std::fmt::Write;

use super::RenameSpansReport;
use crate::trace::{escape_json, Span};

/// Serializes renamed spans into a compact JSON array string.
pub fn format_renamed_spans_json(spans: &[Span]) -> String {
    let items: Vec<String> = spans.iter().map(Span::to_json).collect();
    format!("[{}]", items.join(","))
}

impl RenameSpansReport {
    /// Serializes the rename report and spans into a single-line JSON string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"total_spans\":{},\"renamed_count\":{},\"unchanged_count\":{},\"from_prefix\":\"{}\",\"to_prefix\":\"{}\",\"spans\":{}}}",
            self.total_spans,
            self.renamed_count,
            self.unchanged_count,
            escape_json(&self.from_prefix),
            escape_json(&self.to_prefix),
            format_renamed_spans_json(&self.spans),
        )
    }

    /// Formats the rename summary and resulting spans as human-readable text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe rename-spans (renamed={}/{}, unchanged={}, from=\"{}\", to=\"{}\")\n",
            self.renamed_count,
            self.total_spans,
            self.unchanged_count,
            self.from_prefix,
            self.to_prefix,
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
