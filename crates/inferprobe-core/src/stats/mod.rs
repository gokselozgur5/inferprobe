//! Latency distribution statistics, percentile summary, and ASCII histogram.

mod buckets;
mod format;

pub use buckets::build_histogram_buckets;
pub use format::format_ascii_histogram;

/// Single latency histogram bucket over `[lower_ms, upper_ms]` or `[lower_ms, upper_ms)`.
#[derive(Debug, Clone, PartialEq)]
pub struct HistogramBucket {
    pub lower_ms: f64,
    pub upper_ms: f64,
    pub count: usize,
}

impl HistogramBucket {
    /// Serializes this histogram bucket into a JSON object string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"lower_ms\":{:.3},\"upper_ms\":{:.3},\"count\":{}}}",
            self.lower_ms, self.upper_ms, self.count
        )
    }
}

/// Statistical summary and bucket distribution for millisecond latency samples.
#[derive(Debug, Clone, PartialEq)]
pub struct LatencyStats {
    pub count: usize,
    pub min_ms: f64,
    pub p50_ms: f64,
    pub p90_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
    pub mean_ms: f64,
    pub stddev_ms: f64,
    pub buckets: Vec<HistogramBucket>,
}

impl LatencyStats {
    /// Serializes latency statistics and histogram buckets into single-line JSON.
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.buckets.iter().map(HistogramBucket::to_json).collect();
        format!(
            "{{\"count\":{},\"min_ms\":{:.3},\"p50_ms\":{:.3},\"p90_ms\":{:.3},\"p95_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3},\"mean_ms\":{:.3},\"stddev_ms\":{:.3},\"buckets\":[{}]}}",
            self.count, self.min_ms, self.p50_ms, self.p90_ms, self.p95_ms,
            self.p99_ms, self.max_ms, self.mean_ms, self.stddev_ms, items.join(",")
        )
    }
}
