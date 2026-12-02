//! JSON and human-readable text formatters for group-by reports.

use std::fmt::Write;

use super::{GroupByReport, SpanGroupEntry};
use crate::trace::escape_json;

impl SpanGroupEntry {
    /// Serializes this grouped span entry into a single-line JSON object string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"rank\":{},\"name\":\"{}\",\"count\":{},\"total_ms\":{:.3},\"avg_ms\":{:.3},\"max_ms\":{:.3},\"share_pct\":{:.2}}}",
            self.rank,
            escape_json(&self.name),
            self.count,
            self.total_ms,
            self.avg_ms,
            self.max_ms,
            self.share_pct,
        )
    }
}

impl GroupByReport {
    /// Serializes the full group-by report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.entries.iter().map(SpanGroupEntry::to_json).collect();
        format!(
            "{{\"total_spans\":{},\"unique_span_names\":{},\"limit\":{},\"sort_by\":\"{}\",\"total_duration_ms\":{:.3},\"entries\":[{}]}}",
            self.total_spans,
            self.unique_span_names,
            self.limit,
            self.sort_by.as_str(),
            self.total_duration_ms,
            items.join(","),
        )
    }

    /// Formats the grouped span report as human-readable text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe group-by (showing {}/{} span names, spans={}, sort_by={}, total={:.3}ms)\n",
            self.entries.len(),
            self.unique_span_names,
            self.total_spans,
            self.sort_by.as_str(),
            self.total_duration_ms,
        );
        for e in &self.entries {
            let _ = writeln!(
                out,
                "#{:<2} {:>9.3}ms ({:>5.1}%) {} [count={}, avg={:.3}ms, max={:.3}ms]",
                e.rank, e.total_ms, e.share_pct, e.name, e.count, e.avg_ms, e.max_ms,
            );
        }
        out
    }
}
