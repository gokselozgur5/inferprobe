//! JSON and human-readable text formatters for throughput reports.

use std::fmt::Write;

use super::ThroughputReport;

impl ThroughputReport {
    /// Serializes the throughput report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let min_ops = self
            .min_ops_per_sec
            .map_or_else(|| "null".into(), |v| format!("{v:.3}"));
        format!(
            "{{\"passed\":{},\"span_count\":{},\"wall_clock_ms\":{:.3},\"ops_per_sec\":{:.3},\"min_ops_per_sec\":{}}}",
            self.passed, self.span_count, self.wall_clock_ms, self.ops_per_sec, min_ops,
        )
    }

    /// Formats the throughput metrics and optional floor gate status as text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe throughput (spans={}, wall_clock_ms={:.3}, ops_per_sec={:.3})\n",
            self.span_count, self.wall_clock_ms, self.ops_per_sec,
        );
        if let Some(min_ops) = self.min_ops_per_sec {
            let status = if self.passed { "PASSED" } else { "FAILED" };
            let cmp = if self.passed { ">=" } else { "<" };
            let _ = writeln!(
                out,
                "STATUS: {status} (ops_per_sec={:.3} {cmp} min_ops_per_sec={min_ops:.3})",
                self.ops_per_sec,
            );
        }
        out
    }
}
