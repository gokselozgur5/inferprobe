//! Single-report SLA budget policy and evaluation types.

mod format;
#[cfg(test)]
mod tests;

use crate::compare::BenchReportMetrics;

/// Threshold limits for single-report latency and peak RSS gating.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BudgetPolicy {
    pub max_p50_ms: Option<f64>,
    pub max_p95_ms: Option<f64>,
    pub max_p99_ms: Option<f64>,
    pub max_rss_mb: Option<f64>,
}

impl BudgetPolicy {
    /// Returns `true` when no SLA threshold has been configured.
    pub fn is_empty(&self) -> bool {
        self.max_p50_ms.is_none()
            && self.max_p95_ms.is_none()
            && self.max_p99_ms.is_none()
            && self.max_rss_mb.is_none()
    }
}

/// Evaluation outcome for an individual SLA metric threshold.
#[derive(Debug, Clone, PartialEq)]
pub struct BudgetCheck {
    pub metric: String,
    pub actual: Option<f64>,
    pub limit: f64,
    pub unit: String,
    pub passed: bool,
    pub detail: String,
}

/// Aggregated SLA budget evaluation report across configured checks.
#[derive(Debug, Clone, PartialEq)]
pub struct BudgetReport {
    pub passed: bool,
    pub checks: Vec<BudgetCheck>,
}

/// Evaluates `metrics` against non-empty `policy` latency and RSS thresholds.
pub fn evaluate_budget(
    metrics: &BenchReportMetrics,
    policy: &BudgetPolicy,
) -> Result<BudgetReport, String> {
    if policy.is_empty() {
        return Err("budget policy requires at least one threshold".into());
    }
    let specs = [
        ("p50_ms", Some(metrics.p50_ms), policy.max_p50_ms, "ms"),
        ("p95_ms", Some(metrics.p95_ms), policy.max_p95_ms, "ms"),
        ("p99_ms", Some(metrics.p99_ms), policy.max_p99_ms, "ms"),
        (
            "rss_mb",
            metrics.rss_kb.map(|kb| (kb as f64) / 1024.0),
            policy.max_rss_mb,
            "MB",
        ),
    ];
    let mut checks = Vec::new();
    for (metric, actual_opt, limit_opt, unit) in specs {
        if let Some(limit) = limit_opt {
            checks.push(eval_check(metric, actual_opt, limit, unit)?);
        }
    }
    let passed = checks.iter().all(|c| c.passed);
    Ok(BudgetReport { passed, checks })
}

fn validate_nonneg(label: &str, val: f64) -> Result<(), String> {
    if !val.is_finite() || val < 0.0 {
        return Err(format!("{label} must be finite and >= 0, got {val}"));
    }
    Ok(())
}

fn eval_check(
    metric: &str,
    actual_opt: Option<f64>,
    limit: f64,
    unit: &str,
) -> Result<BudgetCheck, String> {
    validate_nonneg(&format!("max_{metric}"), limit)?;
    let Some(actual) = actual_opt else {
        return Ok(BudgetCheck {
            metric: metric.into(),
            actual: None,
            limit,
            unit: unit.into(),
            passed: false,
            detail: format!("missing rss_kb in report (limit {limit:.3}{unit})"),
        });
    };
    validate_nonneg(metric, actual)?;
    let passed = actual <= limit;
    let cmp = if passed { "<=" } else { ">" };
    Ok(BudgetCheck {
        metric: metric.into(),
        actual: Some(actual),
        limit,
        unit: unit.into(),
        passed,
        detail: format!("{actual:.3}{unit} {cmp} {limit:.3}{unit}"),
    })
}
