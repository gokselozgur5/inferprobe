//! ASCII histogram formatting and human-readable latency summary output.

use std::fmt::Write;

use super::HistogramBucket;

/// Formats histogram buckets into pure ASCII bar rows.
pub fn format_ascii_histogram(buckets: &[HistogramBucket], bar_width: usize) -> String {
    if buckets.is_empty() {
        return String::new();
    }
    let total: usize = buckets.iter().map(|b| b.count).sum();
    let max_c = buckets.iter().map(|b| b.count).max().unwrap_or(0);
    let width = bar_width.max(1);
    let mut out = String::new();
    for (i, b) in buckets.iter().enumerate() {
        let close = if i + 1 == buckets.len() { ']' } else { ')' };
        let fill = if max_c == 0 || b.count == 0 {
            0
        } else {
            ((b.count * width + max_c / 2) / max_c).clamp(1, width)
        };
        let pct = if total == 0 {
            0.0
        } else {
            (b.count as f64) * 100.0 / (total as f64)
        };
        let _ = writeln!(
            out,
            "[{:>8.3}, {:>8.3}{} ms | {:<width$} | {:>5} ({:>5.1}%)",
            b.lower_ms,
            b.upper_ms,
            close,
            "#".repeat(fill),
            b.count,
            pct,
        );
    }
    out
}
