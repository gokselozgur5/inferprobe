//! JSON and human-readable text formatters for tail-latency reports.

use super::{SpanTailEntry, TailLatencyReport};
use crate::trace::escape_json;

impl SpanTailEntry {
    /// Serializes this tail-latency entry into a single-line JSON object string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"rank\":{},\"name\":\"{}\",\"count\":{},\"p50_ms\":{:.3},\"p95_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3}}}",
            self.rank,
            escape_json(&self.name),
            self.count,
            self.p50_ms,
            self.p95_ms,
            self.p99_ms,
            self.max_ms,
        )
    }
}

impl TailLatencyReport {
    /// Serializes the full tail-latency report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.entries.iter().map(SpanTailEntry::to_json).collect();
        format!(
            "{{\"total_spans\":{},\"unique_span_names\":{},\"limit\":{},\"entries\":[{}]}}",
            self.total_spans,
            self.unique_span_names,
            self.limit,
            items.join(","),
        )
    }
}
