//! JSON and human-readable text formatters for trace-diff reports.

use super::{SpanDiffEntry, TraceDiffReport};
use crate::trace::escape_json;

fn fmt_opt_pct(pct: Option<f64>) -> String {
    pct.map_or_else(|| "null".into(), |v| format!("{v:.2}"))
}

impl SpanDiffEntry {
    /// Serializes this span diff entry into a single-line JSON object string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"rank\":{},\"name\":\"{}\",\"baseline_ms\":{:.3},\"candidate_ms\":{:.3},\"delta_ms\":{:.3},\"delta_pct\":{},\"baseline_count\":{},\"candidate_count\":{}}}",
            self.rank,
            escape_json(&self.name),
            self.baseline_ms,
            self.candidate_ms,
            self.delta_ms,
            fmt_opt_pct(self.delta_pct),
            self.baseline_count,
            self.candidate_count,
        )
    }
}

impl TraceDiffReport {
    /// Serializes the full trace-diff report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.entries.iter().map(SpanDiffEntry::to_json).collect();
        format!(
            "{{\"baseline_spans\":{},\"candidate_spans\":{},\"unique_span_names\":{},\"limit\":{},\"baseline_total_ms\":{:.3},\"candidate_total_ms\":{:.3},\"total_delta_ms\":{:.3},\"total_delta_pct\":{},\"entries\":[{}]}}",
            self.baseline_spans,
            self.candidate_spans,
            self.unique_span_names,
            self.limit,
            self.baseline_total_ms,
            self.candidate_total_ms,
            self.total_delta_ms,
            fmt_opt_pct(self.total_delta_pct),
            items.join(","),
        )
    }
}
