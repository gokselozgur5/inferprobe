//! Deterministic trace downsampling by selecting every Nth span.

mod format;
#[cfg(test)]
mod tests;

pub use format::format_sampled_spans_json;

use crate::trace::Span;

/// Summary counts and preserved downsampled spans returned by [`sample_spans`].
#[derive(Debug, Clone, PartialEq)]
pub struct SampleReport {
    pub total_spans: usize,
    pub sampled_spans: usize,
    pub every: usize,
    pub total_duration_ms: f64,
    pub spans: Vec<Span>,
}

/// Selects every `every`-th span (`index % every == 0`), preserving order and metadata.
pub fn sample_spans(spans: &[Span], every: usize) -> Result<SampleReport, String> {
    if spans.is_empty() {
        return Err("cannot sample trace: trace contains no spans".into());
    }
    if every == 0 {
        return Err("sample interval 'every' must be >= 1, got 0".into());
    }
    let sampled: Vec<Span> = spans
        .iter()
        .enumerate()
        .filter(|(idx, _)| idx % every == 0)
        .map(|(_, span)| span.clone())
        .collect();
    let total_us: u128 = sampled.iter().map(|s| u128::from(s.duration_us)).sum();
    Ok(SampleReport {
        total_spans: spans.len(),
        sampled_spans: sampled.len(),
        every,
        total_duration_ms: (total_us as f64) / 1000.0,
        spans: sampled,
    })
}
