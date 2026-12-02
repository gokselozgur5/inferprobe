//! Per-span-name regression gating across baseline and candidate traces.

mod format;
#[cfg(test)]
mod tests;

use crate::diff_traces::diff_traces;
use crate::trace::Span;

/// Matching span name whose candidate duration regressed beyond the threshold.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanRegression {
    pub name: String,
    pub baseline_ms: f64,
    pub candidate_ms: f64,
    pub delta_ms: f64,
    pub regression_pct: f64,
    pub baseline_count: usize,
    pub candidate_count: usize,
}

/// Aggregated per-span-name regression gate report across two traces.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckDiffReport {
    pub passed: bool,
    pub max_regression_pct: f64,
    pub baseline_spans: usize,
    pub candidate_spans: usize,
    pub compared_names: usize,
    pub regressions: Vec<SpanRegression>,
}

/// Flags matching span names (`baseline_ms > 0.0`) exceeding `max_regression_pct`.
pub fn check_diff_regressions(
    baseline: &[Span],
    candidate: &[Span],
    max_regression_pct: f64,
) -> Result<CheckDiffReport, String> {
    if !max_regression_pct.is_finite() || max_regression_pct < 0.0 {
        return Err(format!(
            "max_regression_pct must be finite and >= 0, got {max_regression_pct}"
        ));
    }
    let diff = diff_traces(baseline, candidate, usize::MAX)?;
    let (mut compared_names, mut regressions) = (0usize, Vec::new());
    for e in diff.entries {
        let Some(regression_pct) = e
            .delta_pct
            .filter(|_| e.baseline_ms > 0.0 && e.candidate_count > 0)
        else {
            continue;
        };
        compared_names += 1;
        if regression_pct > max_regression_pct {
            regressions.push(SpanRegression {
                name: e.name,
                baseline_ms: e.baseline_ms,
                candidate_ms: e.candidate_ms,
                delta_ms: e.delta_ms,
                regression_pct,
                baseline_count: e.baseline_count,
                candidate_count: e.candidate_count,
            });
        }
    }
    regressions.sort_by(|a, b| {
        b.regression_pct
            .total_cmp(&a.regression_pct)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(CheckDiffReport {
        passed: regressions.is_empty(),
        max_regression_pct,
        baseline_spans: diff.baseline_spans,
        candidate_spans: diff.candidate_spans,
        compared_names,
        regressions,
    })
}
