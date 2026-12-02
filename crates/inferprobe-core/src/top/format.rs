//! JSON and human-readable text formatters for top-spans reports.

use super::{TopSpanEntry, TopSpansReport};
use crate::trace::escape_json;

impl TopSpanEntry {
    /// Serializes this ranked span entry into a single-line JSON object string.
    pub fn to_json(&self) -> String {
        let rss = self
            .rss_kb
            .map_or_else(|| "null".into(), |kb| kb.to_string());
        format!(
            "{{\"rank\":{},\"index\":{},\"name\":\"{}\",\"stage\":\"{}\",\"device\":\"{}\",\"duration_ms\":{:.3},\"share_pct\":{:.2},\"rss_kb\":{}}}",
            self.rank,
            self.index,
            escape_json(&self.name),
            escape_json(&self.stage),
            escape_json(&self.device),
            self.duration_ms,
            self.share_pct,
            rss,
        )
    }
}

impl TopSpansReport {
    /// Serializes the full top-spans report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.entries.iter().map(TopSpanEntry::to_json).collect();
        format!(
            "{{\"total_spans\":{},\"limit\":{},\"total_duration_ms\":{:.3},\"entries\":[{}]}}",
            self.total_spans,
            self.limit,
            self.total_duration_ms,
            items.join(","),
        )
    }
}
