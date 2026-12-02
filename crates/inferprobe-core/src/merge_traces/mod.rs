//! Deterministic multi-trace span merger and summary builder.

mod format;
#[cfg(test)]
mod tests;

pub use format::format_merged_spans_json;

use crate::trace::Span;

/// Aggregated summary metrics for a merged trace operation.
#[derive(Debug, Clone, PartialEq)]
pub struct MergeTraceReport {
    pub input_traces: usize,
    pub total_spans: usize,
    pub total_duration_ms: f64,
    pub peak_rss_kb: u64,
    pub min_start_us: u64,
    pub max_end_us: u64,
    pub out_file: Option<String>,
}

/// Merges at least two traces into a span list sorted by `start_us` then `name`.
pub fn merge_traces(inputs: &[Vec<Span>]) -> Result<Vec<Span>, String> {
    if inputs.len() < 2 {
        return Err("merge-traces requires at least 2 input traces".into());
    }
    let total_spans: usize = inputs.iter().map(Vec::len).sum();
    if total_spans == 0 {
        return Err("cannot merge traces: combined traces contain no spans".into());
    }
    let mut merged = Vec::with_capacity(total_spans);
    for trace in inputs {
        merged.extend(trace.iter().cloned());
    }
    merged.sort_by(|a, b| {
        a.start_us
            .cmp(&b.start_us)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(merged)
}

/// Builds a [`MergeTraceReport`] summarizing merged spans and optional output path.
pub fn summarize_merged_traces(
    input_traces: usize,
    spans: &[Span],
    out_file: Option<&str>,
) -> MergeTraceReport {
    let total_us: u128 = spans.iter().map(|s| u128::from(s.duration_us)).sum();
    MergeTraceReport {
        input_traces,
        total_spans: spans.len(),
        total_duration_ms: (total_us as f64) / 1000.0,
        peak_rss_kb: spans.iter().map(|s| s.rss_kb).max().unwrap_or(0),
        min_start_us: spans.iter().map(|s| s.start_us).min().unwrap_or(0),
        max_end_us: spans
            .iter()
            .map(|s| s.start_us.saturating_add(s.duration_us))
            .max()
            .unwrap_or(0),
        out_file: out_file.map(str::to_string),
    }
}
