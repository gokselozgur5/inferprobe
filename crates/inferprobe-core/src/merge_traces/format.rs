//! JSON array, JSON summary, and human-readable text formatters for merged traces.

use std::fmt::Write;

use super::MergeTraceReport;
use crate::trace::{escape_json, Span};

/// Serializes merged spans into a compact JSON array string.
pub fn format_merged_spans_json(spans: &[Span]) -> String {
    let items: Vec<String> = spans.iter().map(Span::to_json).collect();
    format!("[{}]", items.join(","))
}

impl MergeTraceReport {
    /// Serializes the merge summary into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let out_json = self
            .out_file
            .as_ref()
            .map_or_else(|| "null".into(), |p| format!("\"{}\"", escape_json(p)));
        format!(
            "{{\"input_traces\":{},\"total_spans\":{},\"total_duration_ms\":{:.3},\"peak_rss_kb\":{},\"min_start_us\":{},\"max_end_us\":{},\"out_file\":{}}}",
            self.input_traces,
            self.total_spans,
            self.total_duration_ms,
            self.peak_rss_kb,
            self.min_start_us,
            self.max_end_us,
            out_json,
        )
    }

    /// Formats the merge summary as human-readable text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe merge-traces (inputs={}, spans={}, total_duration_ms={:.3}, peak_rss_kb={}",
            self.input_traces, self.total_spans, self.total_duration_ms, self.peak_rss_kb,
        );
        if let Some(path) = &self.out_file {
            let _ = write!(out, ", out={path}");
        }
        out.push_str(")\n");
        let _ = writeln!(
            out,
            "TIME WINDOW: {}us..{}us ({} spans merged)",
            self.min_start_us, self.max_end_us, self.total_spans,
        );
        out
    }
}
