//! JSON and human-readable text formatters for tail-latency reports.

use std::fmt::Write;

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

    /// Formats the tail-latency percentile report as human-readable text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe tail-latency (showing {}/{} span names, spans={})\n",
            self.entries.len(),
            self.unique_span_names,
            self.total_spans,
        );
        for e in &self.entries {
            let _ = writeln!(
                out,
                "#{:<2} p99={:>9.3}ms {} [count={}, p50={:.3}ms, p95={:.3}ms, max={:.3}ms]",
                e.rank, e.p99_ms, e.name, e.count, e.p50_ms, e.p95_ms, e.max_ms,
            );
        }
        out
    }
}
