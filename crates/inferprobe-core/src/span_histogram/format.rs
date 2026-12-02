//! JSON and ASCII text formatters for per-span histogram reports.

use super::SpanHistogramReport;
use crate::stats::{format_ascii_histogram, HistogramBucket};
use crate::trace::escape_json;

impl SpanHistogramReport {
    /// Serializes the span histogram summary and buckets into single-line JSON.
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.buckets.iter().map(HistogramBucket::to_json).collect();
        format!(
            "{{\"name\":\"{}\",\"count\":{},\"min_ms\":{:.3},\"p50_ms\":{:.3},\"p95_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3},\"buckets\":[{}]}}",
            escape_json(&self.name),
            self.count,
            self.min_ms,
            self.p50_ms,
            self.p95_ms,
            self.p99_ms,
            self.max_ms,
            items.join(","),
        )
    }

    /// Formats the span latency summary and ASCII histogram as readable text.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "inferprobe span-histogram name={} count={} min={:.3}ms p50={:.3}ms p95={:.3}ms p99={:.3}ms max={:.3}ms\n",
            self.name,
            self.count,
            self.min_ms,
            self.p50_ms,
            self.p95_ms,
            self.p99_ms,
            self.max_ms,
        );
        out.push_str("histogram:\n");
        out.push_str(&format_ascii_histogram(&self.buckets, 24));
        out
    }
}
