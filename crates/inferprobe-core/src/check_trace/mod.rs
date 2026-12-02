//! Per-span latency and memory outlier gating for execution traces.

mod format;
#[cfg(test)]
mod tests;

use crate::trace::Span;

/// Execution span exceeding at least one configured latency or RSS threshold.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanViolation {
    pub index: usize,
    pub name: String,
    pub stage: String,
    pub device: String,
    pub duration_ms: f64,
    pub rss_kb: u64,
    pub reasons: Vec<String>,
}

/// Aggregated per-span outlier gate report across an execution trace.
#[derive(Debug, Clone, PartialEq)]
pub struct TraceCheckReport {
    pub passed: bool,
    pub total_spans: usize,
    pub max_span_ms: Option<f64>,
    pub max_rss_mb: Option<f64>,
    pub violations: Vec<SpanViolation>,
}

/// Checks `spans` against optional latency (`max_span_ms`) and RSS (`max_rss_mb`) ceilings.
pub fn check_trace_outliers(
    spans: &[Span],
    max_span_ms: Option<f64>,
    max_rss_mb: Option<f64>,
) -> Result<TraceCheckReport, String> {
    if max_span_ms.is_none() && max_rss_mb.is_none() {
        return Err("check-trace requires at least one threshold".into());
    }
    for (label, opt) in [("max_span_ms", max_span_ms), ("max_rss_mb", max_rss_mb)] {
        if let Some(v) = opt.filter(|v| !v.is_finite() || *v < 0.0) {
            return Err(format!("{label} must be finite and >= 0, got {v}"));
        }
    }
    if spans.is_empty() {
        return Err("cannot check trace: trace contains no spans".into());
    }
    let violations: Vec<SpanViolation> = spans
        .iter()
        .enumerate()
        .filter_map(|(index, span)| {
            let duration_ms = (span.duration_us as f64) / 1000.0;
            let rss_mb = (span.rss_kb as f64) / 1024.0;
            let reasons: Vec<String> = [
                ("duration_ms", duration_ms, max_span_ms, "ms"),
                ("rss_mb", rss_mb, max_rss_mb, "MB"),
            ]
            .into_iter()
            .filter_map(|(m, act, lim, u)| {
                lim.filter(|&l| act > l)
                    .map(|l| format!("{m} {act:.3}{u} > {l:.3}{u}"))
            })
            .collect();
            (!reasons.is_empty()).then(|| SpanViolation {
                index,
                name: span.name.clone(),
                stage: span.stage.clone(),
                device: span.device.clone(),
                duration_ms,
                rss_kb: span.rss_kb,
                reasons,
            })
        })
        .collect();
    Ok(TraceCheckReport {
        passed: violations.is_empty(),
        total_spans: spans.len(),
        max_span_ms,
        max_rss_mb,
        violations,
    })
}
