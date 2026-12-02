//! JSON and human-readable text formatters for trace-diff regression reports.

use std::fmt::Write;

use super::{CheckDiffReport, SpanRegression};
use crate::trace::escape_json;

impl SpanRegression {
    /// Serializes this span regression entry into a single-line JSON object string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"name\":\"{}\",\"baseline_ms\":{:.3},\"candidate_ms\":{:.3},\"delta_ms\":{:.3},\"regression_pct\":{:.2},\"baseline_count\":{},\"candidate_count\":{}}}",
            escape_json(&self.name),
            self.baseline_ms,
            self.candidate_ms,
            self.delta_ms,
            self.regression_pct,
            self.baseline_count,
            self.candidate_count,
        )
    }
}

impl CheckDiffReport {
    /// Serializes the full trace-diff regression report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self
            .regressions
            .iter()
            .map(SpanRegression::to_json)
            .collect();
        format!(
            "{{\"passed\":{},\"max_regression_pct\":{:.2},\"baseline_spans\":{},\"candidate_spans\":{},\"compared_names\":{},\"regression_count\":{},\"regressions\":[{}]}}",
            self.passed,
            self.max_regression_pct,
            self.baseline_spans,
            self.candidate_spans,
            self.compared_names,
            self.regressions.len(),
            items.join(","),
        )
    }

    /// Formats the regression gate summary and violations as human-readable text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe check-diff (compared={} names, baseline={} spans, candidate={} spans, max_regression_pct={:.2}%, regressions={})\n",
            self.compared_names,
            self.baseline_spans,
            self.candidate_spans,
            self.max_regression_pct,
            self.regressions.len(),
        );
        for r in &self.regressions {
            let _ = writeln!(
                out,
                "[FAIL] {} +{:.2}% (base={:.3}ms [{}x] -> cand={:.3}ms [{}x], delta={:+.3}ms)",
                r.name,
                r.regression_pct,
                r.baseline_ms,
                r.baseline_count,
                r.candidate_ms,
                r.candidate_count,
                r.delta_ms,
            );
        }
        let status = if self.passed { "PASSED" } else { "FAILED" };
        let _ = writeln!(
            out,
            "STATUS: {status} ({}/{} span names regressed)",
            self.regressions.len(),
            self.compared_names,
        );
        out
    }
}
