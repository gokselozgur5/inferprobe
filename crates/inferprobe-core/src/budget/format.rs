//! JSON and human-readable text formatters for budget gate reports.

use super::{BudgetCheck, BudgetReport};
use crate::trace::escape_json;

impl BudgetCheck {
    /// Serializes this SLA check outcome into a single-line JSON object string.
    pub fn to_json(&self) -> String {
        let actual = self
            .actual
            .map_or_else(|| "null".into(), |v| format!("{v:.4}"));
        format!(
            "{{\"metric\":\"{}\",\"actual\":{},\"limit\":{:.4},\"unit\":\"{}\",\"passed\":{},\"detail\":\"{}\"}}",
            escape_json(&self.metric),
            actual,
            self.limit,
            escape_json(&self.unit),
            self.passed,
            escape_json(&self.detail),
        )
    }
}

impl BudgetReport {
    /// Serializes the full budget gate report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let checks: Vec<String> = self.checks.iter().map(BudgetCheck::to_json).collect();
        format!(
            "{{\"passed\":{},\"checks\":[{}]}}",
            self.passed,
            checks.join(","),
        )
    }

    /// Formats the budget gate checks and status as human-readable text.
    pub fn to_text(&self) -> String {
        let mut out = String::from("inferprobe budget\n");
        for c in &self.checks {
            let tag = if c.passed { "PASS" } else { "FAIL" };
            out.push_str(&format!("[{tag}] {}: {}\n", c.metric, c.detail));
        }
        let passed_count = self.checks.iter().filter(|c| c.passed).count();
        let failed_count = self.checks.len() - passed_count;
        let status = if self.passed { "PASSED" } else { "FAILED" };
        out.push_str(&format!(
            "STATUS: {status} ({passed_count}/{} checks passed, {failed_count} failed)\n",
            self.checks.len(),
        ));
        out
    }
}
