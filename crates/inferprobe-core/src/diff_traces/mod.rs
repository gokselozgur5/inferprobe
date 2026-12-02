//! Per-span latency diffing and regression ranking across two execution traces.

mod format;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use crate::trace::Span;

/// Per-span-name latency delta between baseline and candidate traces.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanDiffEntry {
    pub rank: usize,
    pub name: String,
    pub baseline_ms: f64,
    pub candidate_ms: f64,
    pub delta_ms: f64,
    pub delta_pct: Option<f64>,
    pub baseline_count: usize,
    pub candidate_count: usize,
}

/// Aggregated per-span latency diff report between baseline and candidate traces.
#[derive(Debug, Clone, PartialEq)]
pub struct TraceDiffReport {
    pub baseline_spans: usize,
    pub candidate_spans: usize,
    pub unique_span_names: usize,
    pub limit: usize,
    pub baseline_total_ms: f64,
    pub candidate_total_ms: f64,
    pub total_delta_ms: f64,
    pub total_delta_pct: Option<f64>,
    pub entries: Vec<SpanDiffEntry>,
}

fn sum_by_name<'a>(
    spans: &'a [Span],
    map: &mut BTreeMap<&'a str, (u128, usize, u128, usize)>,
    is_cand: bool,
) -> u128 {
    let mut total = 0u128;
    for s in spans {
        let dur = u128::from(s.duration_us);
        let e = map.entry(s.name.as_str()).or_default();
        if is_cand {
            (e.2, e.3) = (e.2 + dur, e.3 + 1);
        } else {
            (e.0, e.1) = (e.0 + dur, e.1 + 1);
        }
        total += dur;
    }
    total
}

fn pct_delta(base_us: u128, delta_us: i128) -> Option<f64> {
    (base_us > 0).then(|| ((delta_us as f64) * 100.0) / (base_us as f64))
}

/// Aggregates durations per span name and ranks top `limit` entries by descending `|delta_ms|`.
pub fn diff_traces(
    baseline: &[Span],
    candidate: &[Span],
    limit: usize,
) -> Result<TraceDiffReport, String> {
    if baseline.is_empty() {
        return Err("cannot diff traces: baseline trace contains no spans".into());
    }
    if candidate.is_empty() {
        return Err("cannot diff traces: candidate trace contains no spans".into());
    }
    if limit == 0 {
        return Err("diff-traces limit must be >= 1, got 0".into());
    }
    let mut map = BTreeMap::new();
    let (base_total_us, cand_total_us) = (
        sum_by_name(baseline, &mut map, false),
        sum_by_name(candidate, &mut map, true),
    );
    let unique_span_names = map.len();
    let mut rows: Vec<_> = map.into_iter().collect();
    rows.sort_by(|a, b| {
        b.1 .2
            .abs_diff(b.1 .0)
            .cmp(&a.1 .2.abs_diff(a.1 .0))
            .then_with(|| a.0.cmp(b.0))
    });
    rows.truncate(limit);
    let entries = rows
        .into_iter()
        .enumerate()
        .map(|(i, (name, (bu, bc, cu, cc)))| {
            let d = cu as i128 - bu as i128;
            SpanDiffEntry {
                rank: i + 1,
                name: name.to_string(),
                baseline_ms: (bu as f64) / 1000.0,
                candidate_ms: (cu as f64) / 1000.0,
                delta_ms: (d as f64) / 1000.0,
                delta_pct: pct_delta(bu, d),
                baseline_count: bc,
                candidate_count: cc,
            }
        })
        .collect();
    let total_d = cand_total_us as i128 - base_total_us as i128;
    Ok(TraceDiffReport {
        baseline_spans: baseline.len(),
        candidate_spans: candidate.len(),
        unique_span_names,
        limit,
        baseline_total_ms: (base_total_us as f64) / 1000.0,
        candidate_total_ms: (cand_total_us as f64) / 1000.0,
        total_delta_ms: (total_d as f64) / 1000.0,
        total_delta_pct: pct_delta(base_total_us, total_d),
        entries,
    })
}
