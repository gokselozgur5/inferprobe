//! Single-report SLA budget policy and evaluation types.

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
