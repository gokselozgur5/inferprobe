//! JSON and human-readable text formatters for trace sampling reports.

use std::fmt::Write;

use super::SampleReport;
use crate::trace::Span;

/// Serializes sampled spans into a compact JSON array string.
pub fn format_sampled_spans_json(spans: &[Span]) -> String {
    let items: Vec<String> = spans.iter().map(Span::to_json).collect();
    format!("[{}]", items.join(","))
}

impl SampleReport {
    /// Serializes the sample report and sampled spans into a single-line JSON string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"total_spans\":{},\"sampled_spans\":{},\"every\":{},\"total_duration_ms\":{:.3},\"spans\":{}}}",
            self.total_spans,
            self.sampled_spans,
            self.every,
            self.total_duration_ms,
            format_sampled_spans_json(&self.spans),
        )
    }

    /// Formats the sample summary and downsampled spans as human-readable text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe sample (sampled={}/{}, every={}, total_duration_ms={:.3})\n",
            self.sampled_spans, self.total_spans, self.every, self.total_duration_ms,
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
