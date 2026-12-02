//! Slowest-span ranking and bottleneck analysis for execution traces.

mod format;
#[cfg(test)]
mod tests;

use crate::trace::Span;

/// Ranked execution span entry sorted by descending latency.
#[derive(Debug, Clone, PartialEq)]
pub struct TopSpanEntry {
    pub rank: usize,
    pub index: usize,
    pub name: String,
    pub stage: String,
    pub device: String,
    pub duration_ms: f64,
    pub share_pct: f64,
    pub rss_kb: Option<u64>,
}

/// Aggregated slowest-span bottleneck report across an execution trace.
#[derive(Debug, Clone, PartialEq)]
pub struct TopSpansReport {
    pub total_spans: usize,
    pub limit: usize,
    pub total_duration_ms: f64,
    pub entries: Vec<TopSpanEntry>,
}

/// Ranks `spans` by descending duration and returns up to `limit` bottleneck entries.
pub fn top_spans(spans: &[Span], limit: usize) -> Result<TopSpansReport, String> {
    if spans.is_empty() {
        return Err("cannot rank top spans: trace contains no spans".into());
    }
    if limit == 0 {
        return Err("top limit must be >= 1, got 0".into());
    }
    let total_us: u128 = spans.iter().map(|s| u128::from(s.duration_us)).sum();
    let mut indexed: Vec<(usize, &Span)> = spans.iter().enumerate().collect();
    indexed.sort_by(|&(ia, a), &(ib, b)| {
        b.duration_us
            .cmp(&a.duration_us)
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| ia.cmp(&ib))
    });
    indexed.truncate(limit);
    let entries = indexed
        .into_iter()
        .enumerate()
        .map(|(pos, (index, span))| TopSpanEntry {
            rank: pos + 1,
            index,
            name: span.name.clone(),
            stage: span.stage.clone(),
            device: span.device.clone(),
            duration_ms: (span.duration_us as f64) / 1000.0,
            share_pct: if total_us > 0 {
                (span.duration_us as f64) * 100.0 / (total_us as f64)
            } else {
                0.0
            },
            rss_kb: (span.rss_kb > 0).then_some(span.rss_kb),
        })
        .collect();
    Ok(TopSpansReport {
        total_spans: spans.len(),
        limit,
        total_duration_ms: (total_us as f64) / 1000.0,
        entries,
    })
}
