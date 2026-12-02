//! JSON and human-readable text formatters for monotonic order reports.

use super::{CheckOrderReport, OrderViolation};
use crate::trace::escape_json;

impl OrderViolation {
    /// Serializes this order violation entry into a single-line JSON object string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"index\":{},\"name\":\"{}\",\"start_us\":{},\"prev_start_us\":{}}}",
            self.index,
            escape_json(&self.name),
            self.start_us,
            self.prev_start_us,
        )
    }
}

impl CheckOrderReport {
    /// Serializes the full monotonic order report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self
            .violations
            .iter()
            .map(OrderViolation::to_json)
            .collect();
        format!(
            "{{\"passed\":{},\"total_spans\":{},\"violation_count\":{},\"violations\":[{}]}}",
            self.passed,
            self.total_spans,
            self.violation_count,
            items.join(","),
        )
    }
}
