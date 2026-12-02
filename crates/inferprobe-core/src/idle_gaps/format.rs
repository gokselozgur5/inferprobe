//! JSON and human-readable text formatters for idle-gap reports.

use std::fmt::Write;

use super::{IdleGap, IdleGapsReport};

impl IdleGap {
    /// Serializes this idle gap entry into a single-line JSON object string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"rank\":{},\"start_us\":{},\"end_us\":{},\"gap_ms\":{:.3}}}",
            self.rank, self.start_us, self.end_us, self.gap_ms
        )
    }
}

impl IdleGapsReport {
    /// Serializes the full idle-gap report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.gaps.iter().map(IdleGap::to_json).collect();
        format!(
            "{{\"total_spans\":{},\"min_gap_ms\":{:.3},\"limit\":{},\"gap_count\":{},\"total_idle_ms\":{:.3},\"gaps\":[{}]}}",
            self.total_spans,
            self.min_gap_ms,
            self.limit,
            self.gap_count,
            self.total_idle_ms,
            items.join(","),
        )
    }

    /// Formats the idle-gap summary and ranked gaps as human-readable text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe gaps (showing {}/{} gaps, spans={}, min_gap_ms={:.3}ms, total_idle={:.3}ms)\n",
            self.gaps.len(),
            self.gap_count,
            self.total_spans,
            self.min_gap_ms,
            self.total_idle_ms,
        );
        for g in &self.gaps {
            let _ = writeln!(
                out,
                "#{:<2} {:>9.3}ms [{}..{}us]",
                g.rank, g.gap_ms, g.start_us, g.end_us,
            );
        }
        out
    }
}
