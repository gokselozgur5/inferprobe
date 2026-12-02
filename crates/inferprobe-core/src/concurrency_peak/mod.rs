//! Deterministic sweep-line peak concurrency analysis for execution traces.

mod format;
#[cfg(test)]
mod tests;

use crate::trace::Span;

/// Aggregated peak concurrency metrics and optional ceiling gate result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConcurrencyPeakReport {
    pub passed: bool,
    pub total_spans: usize,
    pub peak_concurrent: usize,
    pub peak_at_us: u64,
    pub max_concurrent: Option<usize>,
}

/// Computes peak simultaneous active spans over `[start_us, start_us + duration_us]` intervals.
///
/// Positive-duration end events are ordered before start events at the same timestamp, while
/// zero-duration ends are ordered after starts so instant spans count at `start_us`.
pub fn analyze_concurrency_peak(
    spans: &[Span],
    max_concurrent: Option<usize>,
) -> Result<ConcurrencyPeakReport, String> {
    if max_concurrent == Some(0) {
        return Err("max_concurrent must be >= 1, got 0".into());
    }
    if spans.is_empty() {
        return Err("cannot analyze concurrency peak: trace contains no spans".into());
    }
    let mut events: Vec<(u64, u8)> = Vec::with_capacity(spans.len() * 2);
    for span in spans {
        let end_us = span.start_us.saturating_add(span.duration_us);
        events.push((span.start_us, 1));
        events.push((end_us, if end_us > span.start_us { 0 } else { 2 }));
    }
    events.sort_unstable();
    let (mut active, mut peak_concurrent, mut peak_at_us) = (0usize, 0usize, 0u64);
    for (ts, kind) in events {
        if kind == 1 {
            active += 1;
            if active > peak_concurrent {
                peak_concurrent = active;
                peak_at_us = ts;
            }
        } else {
            active -= 1;
        }
    }
    Ok(ConcurrencyPeakReport {
        passed: max_concurrent.is_none_or(|limit| peak_concurrent <= limit),
        total_spans: spans.len(),
        peak_concurrent,
        peak_at_us,
        max_concurrent,
    })
}
