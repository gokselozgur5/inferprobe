//! Per-span-name tail latency percentile breakdown for execution traces.

mod format;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use crate::histogram::percentile;
use crate::trace::Span;

/// Per-span-name tail latency percentile summary.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanTailEntry {
    pub rank: usize,
    pub name: String,
    pub count: usize,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
}

/// Ranked per-span-name tail latency report across an execution trace.
#[derive(Debug, Clone, PartialEq)]
pub struct TailLatencyReport {
    pub total_spans: usize,
    pub unique_span_names: usize,
    pub limit: usize,
    pub entries: Vec<SpanTailEntry>,
}

fn build_entry(name: &str, mut samples_ms: Vec<f64>) -> SpanTailEntry {
    samples_ms.sort_by(f64::total_cmp);
    SpanTailEntry {
        rank: 0,
        name: name.to_string(),
        count: samples_ms.len(),
        p50_ms: percentile(&samples_ms, 50.0),
        p95_ms: percentile(&samples_ms, 95.0),
        p99_ms: percentile(&samples_ms, 99.0),
        max_ms: samples_ms[samples_ms.len() - 1],
    }
}

/// Computes per-span-name percentiles sorted by descending `p99_ms`, returning up to `limit`.
pub fn tail_latency_by_name(spans: &[Span], limit: usize) -> Result<TailLatencyReport, String> {
    if spans.is_empty() {
        return Err("cannot compute tail latency: trace contains no spans".into());
    }
    if limit == 0 {
        return Err("tail-latency limit must be >= 1, got 0".into());
    }
    let mut grouped: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    for s in spans {
        grouped
            .entry(&s.name)
            .or_default()
            .push(s.duration_us as f64 / 1000.0);
    }
    let unique_span_names = grouped.len();
    let mut entries: Vec<_> = grouped
        .into_iter()
        .map(|(n, s)| build_entry(n, s))
        .collect();
    entries.sort_by(|a, b| {
        b.p99_ms
            .total_cmp(&a.p99_ms)
            .then_with(|| a.name.cmp(&b.name))
    });
    entries.truncate(limit);
    entries
        .iter_mut()
        .enumerate()
        .for_each(|(i, e)| e.rank = i + 1);
    Ok(TailLatencyReport {
        total_spans: spans.len(),
        unique_span_names,
        limit,
        entries,
    })
}
