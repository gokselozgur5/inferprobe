//! JSON and human-readable text formatters for total-duration gate reports.

use super::CheckTotalReport;

impl CheckTotalReport {
    /// Serializes the total-duration gate report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"passed\":{},\"span_count\":{},\"total_duration_ms\":{:.3},\"wall_clock_ms\":{:.3},\"max_total_ms\":{:.3}}}",
            self.passed,
            self.span_count,
            self.total_duration_ms,
            self.wall_clock_ms,
            self.max_total_ms
        )
    }

    /// Formats the total-duration gate summary and pass/fail status as text.
    pub fn to_text(&self) -> String {
        let status = if self.passed { "PASSED" } else { "FAILED" };
        let cmp = if self.passed { "<=" } else { ">" };
        format!(
            "inferprobe check-total (spans={}, total_duration_ms={:.3}ms, wall_clock_ms={:.3}ms, max_total_ms={:.3}ms)\nSTATUS: {status} (total_duration_ms={:.3}ms {cmp} max_total_ms={:.3}ms)\n",
            self.span_count,
            self.total_duration_ms,
            self.wall_clock_ms,
            self.max_total_ms,
            self.total_duration_ms,
            self.max_total_ms,
        )
    }
}
