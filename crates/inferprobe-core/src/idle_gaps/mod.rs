//! Deterministic idle-gap detection between merged execution trace intervals.

mod format;
#[cfg(test)]
mod tests;

use crate::trace::Span;

/// Detected idle period between consecutive merged active span intervals.
#[derive(Debug, Clone, PartialEq)]
pub struct IdleGap {
    pub rank: usize,
    pub start_us: u64,
    pub end_us: u64,
    pub gap_ms: f64,
}

/// Aggregated idle-gap summary and ranked gaps across an execution trace.
#[derive(Debug, Clone, PartialEq)]
pub struct IdleGapsReport {
    pub total_spans: usize,
    pub min_gap_ms: f64,
    pub limit: usize,
    pub gap_count: usize,
    pub total_idle_ms: f64,
    pub gaps: Vec<IdleGap>,
}

/// Merges overlapping `[start_us, start_us + duration_us]` spans and ranks gaps `>= min_gap_ms`.
pub fn find_idle_gaps(
    spans: &[Span],
    min_gap_ms: f64,
    limit: usize,
) -> Result<IdleGapsReport, String> {
    if spans.is_empty() {
        return Err("cannot find idle gaps: trace contains no spans".into());
    }
    if !min_gap_ms.is_finite() || min_gap_ms < 0.0 {
        return Err(format!(
            "min_gap_ms must be finite and >= 0, got {min_gap_ms}"
        ));
    }
    if limit == 0 {
        return Err("gaps limit must be >= 1, got 0".into());
    }
    let min_gap_ms = if min_gap_ms == 0.0 { 0.0 } else { min_gap_ms };
    let mut intervals: Vec<(u64, u64)> = spans
        .iter()
        .map(|s| (s.start_us, s.start_us.saturating_add(s.duration_us)))
        .collect();
    intervals.sort_unstable();
    let mut merged: Vec<(u64, u64)> = Vec::with_capacity(intervals.len());
    for (start, end) in intervals {
        if let Some(last) = merged.last_mut().filter(|last| start <= last.1) {
            last.1 = last.1.max(end);
        } else {
            merged.push((start, end));
        }
    }
    let mut total_idle_us = 0u128;
    let mut gaps: Vec<IdleGap> = merged
        .windows(2)
        .filter_map(|w| {
            let gap_us = w[1].0 - w[0].1;
            let gap_ms = (gap_us as f64) / 1000.0;
            (gap_ms >= min_gap_ms).then(|| {
                total_idle_us += u128::from(gap_us);
                IdleGap {
                    rank: 0,
                    start_us: w[0].1,
                    end_us: w[1].0,
                    gap_ms,
                }
            })
        })
        .collect();
    let gap_count = gaps.len();
    gaps.sort_by(|a, b| {
        b.gap_ms
            .total_cmp(&a.gap_ms)
            .then_with(|| a.start_us.cmp(&b.start_us))
    });
    gaps.truncate(limit);
    for (i, g) in gaps.iter_mut().enumerate() {
        g.rank = i + 1;
    }
    Ok(IdleGapsReport {
        total_spans: spans.len(),
        min_gap_ms,
        limit,
        gap_count,
        total_idle_ms: (total_idle_us as f64) / 1000.0,
        gaps,
    })
}
