//! Per-span-name latency aggregation and ranking for execution traces.

mod format;
#[cfg(test)]
mod tests;

use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::trace::Span;

/// Metric used to rank aggregated span-name groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupSortBy {
    Total,
    Count,
    Avg,
    Max,
}

impl GroupSortBy {
    /// Parses a sort key (`total`, `count`, `avg`, or `max`).
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "total" => Ok(Self::Total),
            "count" => Ok(Self::Count),
            "avg" => Ok(Self::Avg),
            "max" => Ok(Self::Max),
            _ => Err(format!(
                "invalid --sort-by value '{raw}' (expected total|count|avg|max)"
            )),
        }
    }

    /// Returns the canonical lowercase key for this sort mode.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Total => "total",
            Self::Count => "count",
            Self::Avg => "avg",
            Self::Max => "max",
        }
    }
}

/// Aggregated latency statistics for a single span name.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanGroupEntry {
    pub rank: usize,
    pub name: String,
    pub count: usize,
    pub total_ms: f64,
    pub avg_ms: f64,
    pub max_ms: f64,
    pub share_pct: f64,
}

/// Ranked per-span-name aggregation report across an execution trace.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupByReport {
    pub total_spans: usize,
    pub unique_span_names: usize,
    pub limit: usize,
    pub sort_by: GroupSortBy,
    pub total_duration_ms: f64,
    pub entries: Vec<SpanGroupEntry>,
}

fn cmp_group_rows(
    sort_by: GroupSortBy,
    (na, &(ca, ta, ma)): (&str, &(usize, u128, u64)),
    (nb, &(cb, tb, mb)): (&str, &(usize, u128, u64)),
) -> Ordering {
    let metric = match sort_by {
        GroupSortBy::Total => tb.cmp(&ta),
        GroupSortBy::Count => cb.cmp(&ca),
        GroupSortBy::Avg => tb
            .checked_mul(ca as u128)
            .zip(ta.checked_mul(cb as u128))
            .map_or_else(
                || (tb as f64 / cb as f64).total_cmp(&(ta as f64 / ca as f64)),
                |(lb, la)| lb.cmp(&la),
            ),
        GroupSortBy::Max => mb.cmp(&ma),
    };
    metric.then_with(|| na.cmp(nb))
}

/// Aggregates span counts and latencies per span `name`, returning top `limit` groups.
pub fn group_spans(
    spans: &[Span],
    sort_by: GroupSortBy,
    limit: usize,
) -> Result<GroupByReport, String> {
    if spans.is_empty() {
        return Err("cannot group spans: trace contains no spans".into());
    }
    if limit == 0 {
        return Err("group-by limit must be >= 1, got 0".into());
    }
    let mut map: BTreeMap<&str, (usize, u128, u64)> = BTreeMap::new();
    let mut total_us = 0u128;
    for s in spans {
        let e = map.entry(s.name.as_str()).or_default();
        (e.0, e.1, e.2) = (
            e.0 + 1,
            e.1 + u128::from(s.duration_us),
            e.2.max(s.duration_us),
        );
        total_us += u128::from(s.duration_us);
    }
    let unique_span_names = map.len();
    let mut rows: Vec<_> = map.into_iter().collect();
    rows.sort_by(|a, b| cmp_group_rows(sort_by, (a.0, &a.1), (b.0, &b.1)));
    rows.truncate(limit);
    let entries = rows
        .into_iter()
        .enumerate()
        .map(|(i, (name, (count, sum_us, max_us)))| SpanGroupEntry {
            rank: i + 1,
            name: name.to_string(),
            count,
            total_ms: (sum_us as f64) / 1000.0,
            avg_ms: (sum_us as f64) / ((count as f64) * 1000.0),
            max_ms: (max_us as f64) / 1000.0,
            share_pct: if total_us > 0 {
                (sum_us as f64) * 100.0 / (total_us as f64)
            } else {
                0.0
            },
        })
        .collect();
    Ok(GroupByReport {
        total_spans: spans.len(),
        unique_span_names,
        limit,
        sort_by,
        total_duration_ms: (total_us as f64) / 1000.0,
        entries,
    })
}
