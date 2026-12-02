//! JSON and human-readable text formatters for trace slicing reports.

use std::fmt::Write;

use super::SliceTraceReport;
use crate::trace::Span;

/// Serializes sliced spans into a compact JSON array string.
pub fn format_sliced_spans_json(spans: &[Span]) -> String {
    let items: Vec<String> = spans.iter().map(Span::to_json).collect();
    format!("[{}]", items.join(","))
}

impl SliceTraceReport {
    /// Serializes the slice report and matched spans into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let start = self
            .start_us
            .map_or_else(|| "null".into(), |v| v.to_string());
        let end = self.end_us.map_or_else(|| "null".into(), |v| v.to_string());
        format!(
            "{{\"total_spans\":{},\"matched_spans\":{},\"total_duration_ms\":{:.3},\"start_us\":{},\"end_us\":{},\"spans\":{}}}",
            self.total_spans,
            self.matched_spans,
            self.total_duration_ms,
            start,
            end,
            format_sliced_spans_json(&self.spans),
        )
    }

    /// Formats the slice summary and matched spans as human-readable text.
    pub fn to_text(&self) -> String {
        let start_label = self.start_us.map_or_else(|| "0".into(), |v| v.to_string());
        let end_label = self.end_us.map_or_else(|| "max".into(), |v| v.to_string());
        let mut out = format!(
            "inferprobe slice-trace (matched={}/{}, window={}..{}us, total_duration_ms={:.3})\n",
            self.matched_spans, self.total_spans, start_label, end_label, self.total_duration_ms,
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
