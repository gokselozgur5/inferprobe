//! JSON and human-readable text formatters for timeline reports.

use super::TimelineReport;

impl TimelineReport {
    /// Serializes the timeline report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"span_count\":{},\"min_start_us\":{},\"max_end_us\":{},\"wall_clock_ms\":{:.3},\"total_span_ms\":{:.3},\"concurrency_factor\":{:.3}}}",
            self.span_count,
            self.min_start_us,
            self.max_end_us,
            self.wall_clock_ms,
            self.total_span_ms,
            self.concurrency_factor,
        )
    }

    /// Formats the timeline report as human-readable text.
    pub fn to_text(&self) -> String {
        format!(
            "inferprobe timeline (spans={}, window={}..{}us)\nwall_clock: {:.3}ms | total_span: {:.3}ms | concurrency: {:.3}x\n",
            self.span_count,
            self.min_start_us,
            self.max_end_us,
            self.wall_clock_ms,
            self.total_span_ms,
            self.concurrency_factor,
        )
    }
}
