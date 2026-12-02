//! JSON and human-readable text formatters for cardinality reports.

use std::fmt::Write;

use super::{CardinalityNameCount, CardinalityReport};
use crate::trace::escape_json;

impl CardinalityNameCount {
    /// Serializes this span-name count entry into a single-line JSON object string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"name\":\"{}\",\"count\":{}}}",
            escape_json(&self.name),
            self.count,
        )
    }
}

impl CardinalityReport {
    /// Serializes the full cardinality report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let max_unique = self
            .max_unique
            .map_or_else(|| "null".into(), |v| v.to_string());
        let items: Vec<String> = self
            .top_names
            .iter()
            .map(CardinalityNameCount::to_json)
            .collect();
        format!(
            "{{\"passed\":{},\"total_spans\":{},\"unique_names\":{},\"max_unique\":{},\"limit\":{},\"top_names\":[{}]}}",
            self.passed,
            self.total_spans,
            self.unique_names,
            max_unique,
            self.limit,
            items.join(","),
        )
    }

    /// Formats the cardinality summary, top span names, and optional gate status as text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe cardinality (showing {}/{} unique names, spans={})\n",
            self.top_names.len(),
            self.unique_names,
            self.total_spans,
        );
        for (i, entry) in self.top_names.iter().enumerate() {
            let _ = writeln!(out, "#{:<2} {:>6}x {}", i + 1, entry.count, entry.name);
        }
        if let Some(max) = self.max_unique {
            let status = if self.passed { "PASSED" } else { "FAILED" };
            let cmp = if self.passed { "<=" } else { ">" };
            let _ = writeln!(
                out,
                "STATUS: {status} (unique_names={} {cmp} max_unique={max})",
                self.unique_names,
            );
        }
        out
    }
}
