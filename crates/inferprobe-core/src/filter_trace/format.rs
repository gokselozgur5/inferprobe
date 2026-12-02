//! JSON and human-readable text formatters for trace filtering reports.

use std::fmt::Write;

use super::FilterTraceReport;
use crate::trace::{escape_json, Span};

/// Serializes filtered spans into a compact JSON array string.
pub fn format_filtered_spans_json(spans: &[Span]) -> String {
    let items: Vec<String> = spans.iter().map(Span::to_json).collect();
    format!("[{}]", items.join(","))
}

impl FilterTraceReport {
    /// Serializes the filter report and matched spans into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let min_ms = self
            .min_duration_ms
            .map_or_else(|| "null".into(), |v| format!("{v:.3}"));
        let name_sub = self
            .name_contains
            .as_ref()
            .map_or_else(|| "null".into(), |s| format!("\"{}\"", escape_json(s)));
        format!(
            "{{\"total_spans\":{},\"matched_spans\":{},\"total_duration_ms\":{:.3},\"min_duration_ms\":{},\"name_contains\":{},\"spans\":{}}}",
            self.total_spans,
            self.matched_spans,
            self.total_duration_ms,
            min_ms,
            name_sub,
            format_filtered_spans_json(&self.spans),
        )
    }

    /// Formats the filter summary and matched spans as human-readable text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe filter-trace (matched={}/{}, total_duration_ms={:.3})\n",
            self.matched_spans, self.total_spans, self.total_duration_ms,
        );
        for (idx, span) in self.spans.iter().enumerate() {
            let _ = writeln!(
                out,
                "  #{} {} [stage={}, device={}, duration={:.3}ms, rss={}kb]",
                idx + 1,
                span.name,
                span.stage,
                span.device,
                (span.duration_us as f64) / 1000.0,
                span.rss_kb,
            );
        }
        out
    }
}
