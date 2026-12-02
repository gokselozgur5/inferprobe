//! JSON and human-readable text formatters for concurrency peak reports.

use std::fmt::Write;

use super::ConcurrencyPeakReport;

impl ConcurrencyPeakReport {
    /// Serializes the concurrency peak report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let max_conc = self
            .max_concurrent
            .map_or_else(|| "null".into(), |v| v.to_string());
        format!(
            "{{\"passed\":{},\"total_spans\":{},\"peak_concurrent\":{},\"peak_at_us\":{},\"max_concurrent\":{}}}",
            self.passed, self.total_spans, self.peak_concurrent, self.peak_at_us, max_conc
        )
    }

    /// Formats the peak concurrency metrics and optional gate status as text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe concurrency-peak (spans={}, peak_concurrent={}, peak_at_us={})\n",
            self.total_spans, self.peak_concurrent, self.peak_at_us,
        );
        if let Some(limit) = self.max_concurrent {
            let status = if self.passed { "PASSED" } else { "FAILED" };
            let cmp = if self.passed { "<=" } else { ">" };
            let _ = writeln!(
                out,
                "STATUS: {status} (peak_concurrent={} {cmp} max_concurrent={limit})",
                self.peak_concurrent,
            );
        }
        out
    }
}
