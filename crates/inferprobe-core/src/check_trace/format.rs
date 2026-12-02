//! JSON and human-readable text formatters for trace outlier reports.

use super::{SpanViolation, TraceCheckReport};
use crate::trace::escape_json;

fn fmt_opt_f64(val: Option<f64>) -> String {
    val.map_or_else(|| "null".into(), |v| format!("{v:.3}"))
}

impl SpanViolation {
    /// Serializes this violating span entry into a single-line JSON object string.
    pub fn to_json(&self) -> String {
        let reasons: Vec<String> = self
            .reasons
            .iter()
            .map(|r| format!("\"{}\"", escape_json(r)))
            .collect();
        format!(
            "{{\"index\":{},\"name\":\"{}\",\"stage\":\"{}\",\"device\":\"{}\",\"duration_ms\":{:.3},\"rss_kb\":{},\"reasons\":[{}]}}",
            self.index,
            escape_json(&self.name),
            escape_json(&self.stage),
            escape_json(&self.device),
            self.duration_ms,
            self.rss_kb,
            reasons.join(","),
        )
    }
}

impl TraceCheckReport {
    /// Serializes the full outlier check report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.violations.iter().map(SpanViolation::to_json).collect();
        format!(
            "{{\"passed\":{},\"total_spans\":{},\"violation_count\":{},\"max_span_ms\":{},\"max_rss_mb\":{},\"violations\":[{}]}}",
            self.passed,
            self.total_spans,
            self.violations.len(),
            fmt_opt_f64(self.max_span_ms),
            fmt_opt_f64(self.max_rss_mb),
            items.join(","),
        )
    }
}
