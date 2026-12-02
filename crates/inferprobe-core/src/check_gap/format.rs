//! JSON and human-readable text formatters for idle-gap gate reports.

use std::fmt::Write;

use super::CheckGapReport;
use crate::idle_gaps::IdleGap;

impl CheckGapReport {
    /// Serializes the idle-gap gate report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.exceeding_gaps.iter().map(IdleGap::to_json).collect();
        format!(
            "{{\"passed\":{},\"total_spans\":{},\"gap_count\":{},\"max_gap_ms\":{:.3},\"max_observed_gap_ms\":{:.3},\"exceeding_gap_count\":{},\"exceeding_gaps\":[{}]}}",
            self.passed, self.total_spans, self.gap_count, self.max_gap_ms,
            self.max_observed_gap_ms, self.exceeding_gap_count, items.join(",")
        )
    }

    /// Formats the idle-gap gate summary, exceeding gaps, and status as text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe check-gap (spans={}, gaps={}, max_gap_ms={:.3}ms, max_observed_gap_ms={:.3}ms, exceeding={})\n",
            self.total_spans, self.gap_count, self.max_gap_ms,
            self.max_observed_gap_ms, self.exceeding_gap_count
        );
        for g in &self.exceeding_gaps {
            let _ = writeln!(
                out,
                "[FAIL] #{} {:.3}ms [{}..{}us] > {:.3}ms",
                g.rank, g.gap_ms, g.start_us, g.end_us, self.max_gap_ms
            );
        }
        let status = if self.passed { "PASSED" } else { "FAILED" };
        let cmp = if self.passed { "<=" } else { ">" };
        let _ = writeln!(
            out, "STATUS: {status} (max_observed_gap_ms={:.3}ms {cmp} max_gap_ms={:.3}ms, {}/{} gaps exceeded)",
            self.max_observed_gap_ms, self.max_gap_ms, self.exceeding_gap_count, self.gap_count
        );
        out
    }
}
