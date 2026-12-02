//! Span-name cardinality analysis and maximum unique-name gating.

mod format;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use crate::trace::Span;

/// Occurrence count for a single span name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardinalityNameCount {
    pub name: String,
    pub count: usize,
}

/// Aggregated span-name cardinality report and optional ceiling gate result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardinalityReport {
    pub passed: bool,
    pub total_spans: usize,
    pub unique_names: usize,
    pub max_unique: Option<usize>,
    pub limit: usize,
    pub top_names: Vec<CardinalityNameCount>,
}

/// Counts unique span names, ranks top occurrences, and evaluates an optional ceiling gate.
///
/// Rejects empty traces, `limit == 0`, and `max_unique == Some(0)`.
pub fn analyze_cardinality(
    spans: &[Span],
    max_unique: Option<usize>,
    limit: usize,
) -> Result<CardinalityReport, String> {
    if max_unique == Some(0) {
        return Err("max_unique must be >= 1, got 0".into());
    }
    if limit == 0 {
        return Err("cardinality limit must be >= 1, got 0".into());
    }
    if spans.is_empty() {
        return Err("cannot analyze cardinality: trace contains no spans".into());
    }
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for span in spans {
        *counts.entry(span.name.as_str()).or_insert(0) += 1;
    }
    let unique_names = counts.len();
    let mut rows: Vec<(&str, usize)> = counts.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    rows.truncate(limit);
    let top_names = rows
        .into_iter()
        .map(|(name, count)| CardinalityNameCount {
            name: name.to_string(),
            count,
        })
        .collect();
    Ok(CardinalityReport {
        passed: max_unique.is_none_or(|max| unique_names <= max),
        total_spans: spans.len(),
        unique_names,
        max_unique,
        limit,
        top_names,
    })
}
