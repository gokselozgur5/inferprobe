//! JSON and human-readable text formatters for forbidden span-name reports.

use super::{CheckNamesReport, NameViolation};
use crate::trace::escape_json;

fn json_strs(items: &[String]) -> String {
    items
        .iter()
        .map(|s| format!("\"{}\"", escape_json(s)))
        .collect::<Vec<_>>()
        .join(",")
}

impl NameViolation {
    /// Serializes this violation entry into a single-line JSON object string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"index\":{},\"name\":\"{}\",\"stage\":\"{}\",\"device\":\"{}\",\"matched_patterns\":[{}]}}",
            self.index,
            escape_json(&self.name),
            escape_json(&self.stage),
            escape_json(&self.device),
            json_strs(&self.matched_patterns),
        )
    }
}

impl CheckNamesReport {
    /// Serializes the full name-check report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.violations.iter().map(NameViolation::to_json).collect();
        format!(
            "{{\"passed\":{},\"total_spans\":{},\"violation_count\":{},\"patterns\":[{}],\"violations\":[{}]}}",
            self.passed,
            self.total_spans,
            self.violations.len(),
            json_strs(&self.patterns),
            items.join(","),
        )
    }
}
