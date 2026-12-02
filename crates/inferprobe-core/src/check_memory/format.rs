//! JSON and human-readable text formatters for memory check reports.

use std::fmt::Write;

use super::MemoryCheckReport;
use crate::trace::escape_json;

fn fmt_opt_u64(val: Option<u64>) -> String {
    val.map_or_else(|| "null".into(), |v| v.to_string())
}

impl MemoryCheckReport {
    /// Serializes the memory check report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let viols: Vec<String> = self
            .violations
            .iter()
            .map(|v| format!("\"{}\"", escape_json(v)))
            .collect();
        format!(
            "{{\"passed\":{},\"total_spans\":{},\"measured_spans\":{},\"initial_rss_kb\":{},\"peak_rss_kb\":{},\"final_rss_kb\":{},\"growth_kb\":{},\"max_rss_kb\":{},\"max_growth_kb\":{},\"violations\":[{}]}}",
            self.passed,
            self.total_spans,
            self.measured_spans,
            self.initial_rss_kb,
            self.peak_rss_kb,
            self.final_rss_kb,
            self.growth_kb,
            fmt_opt_u64(self.max_rss_kb),
            fmt_opt_u64(self.max_growth_kb),
            viols.join(","),
        )
    }

    /// Formats memory usage metrics, threshold violations, and status as text.
    pub fn to_text(&self) -> String {
        let mb = |kb: u64| (kb as f64) / 1024.0;
        let mut out = format!(
            "inferprobe check-memory (spans={}, measured={})\n",
            self.total_spans, self.measured_spans,
        );
        let _ = writeln!(
            out,
            "initial={}KB ({:.3}MB), peak={}KB ({:.3}MB), final={}KB ({:.3}MB), growth={}KB ({:.3}MB)",
            self.initial_rss_kb, mb(self.initial_rss_kb),
            self.peak_rss_kb, mb(self.peak_rss_kb),
            self.final_rss_kb, mb(self.final_rss_kb),
            self.growth_kb, mb(self.growth_kb),
        );
        for v in &self.violations {
            let _ = writeln!(out, "[FAIL] {v}");
        }
        let status = if self.passed { "PASSED" } else { "FAILED" };
        let _ = writeln!(
            out,
            "STATUS: {status} ({} violations)",
            self.violations.len()
        );
        out
    }
}
