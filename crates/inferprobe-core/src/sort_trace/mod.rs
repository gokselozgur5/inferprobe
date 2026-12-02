//! Deterministic execution trace span sorter by `(start_us, duration_us, name)`.

mod format;
#[cfg(test)]
mod tests;

pub use format::format_sorted_spans_json;

use crate::trace::Span;

/// Summary counts and deterministically sorted spans returned by [`sort_spans`].
#[derive(Debug, Clone, PartialEq)]
pub struct SortTraceReport {
    pub total_spans: usize,
    pub reordered_count: usize,
    pub was_already_sorted: bool,
    pub spans: Vec<Span>,
}

/// Sorts `spans` deterministically by `(start_us, duration_us, name)`.
///
/// Rejects empty traces and preserves relative order of ties.
pub fn sort_spans(spans: &[Span]) -> Result<SortTraceReport, String> {
    if spans.is_empty() {
        return Err("cannot sort trace: trace contains no spans".into());
    }
    let mut sorted = spans.to_vec();
    sorted.sort_by(|a, b| {
        a.start_us
            .cmp(&b.start_us)
            .then_with(|| a.duration_us.cmp(&b.duration_us))
            .then_with(|| a.name.cmp(&b.name))
    });
    let reordered_count = spans
        .iter()
        .zip(&sorted)
        .filter(|(orig, next)| orig != next)
        .count();
    Ok(SortTraceReport {
        total_spans: spans.len(),
        reordered_count,
        was_already_sorted: reordered_count == 0,
        spans: sorted,
    })
}
