//! JSON and human-readable text formatters for trace summary reports.

use super::TraceSummaryReport;
use crate::trace::escape_json;

impl TraceSummaryReport {
    /// Serializes the trace summary report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let peak_rss = self
            .peak_rss_kb
            .map_or_else(|| "null".into(), |kb| kb.to_string());
        format!(
            "{{\"span_count\":{},\"unique_names\":{},\"total_duration_ms\":{:.3},\"p50_ms\":{:.3},\"p95_ms\":{:.3},\"p99_ms\":{:.3},\"peak_rss_kb\":{},\"slowest_span_name\":\"{}\",\"slowest_duration_ms\":{:.3}}}",
            self.span_count,
            self.unique_names,
            self.total_duration_ms,
            self.p50_ms,
            self.p95_ms,
            self.p99_ms,
            peak_rss,
            escape_json(&self.slowest_span_name),
            self.slowest_duration_ms,
        )
    }

    /// Formats the trace summary report as human-readable text.
    pub fn to_text(&self) -> String {
        let rss = self
            .peak_rss_kb
            .map_or_else(|| "n/a".into(), |kb| format!("{kb}KB"));
        format!(
            "inferprobe summary (spans={}, unique_names={}, total={:.3}ms)\nlatency: p50={:.3}ms, p95={:.3}ms, p99={:.3}ms\npeak_rss: {rss}\nslowest: {} ({:.3}ms)\n",
            self.span_count,
            self.unique_names,
            self.total_duration_ms,
            self.p50_ms,
            self.p95_ms,
            self.p99_ms,
            self.slowest_span_name,
            self.slowest_duration_ms,
        )
    }
}
