//! Host hardware, telemetry, and GPU tool readiness checks.

use crate::trace::escape_json;

/// Readiness severity level for a single doctor check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Pass,
    Warn,
    Fail,
}

impl CheckStatus {
    /// Returns the lowercase wire label for this status.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Warn => "warn",
            Self::Fail => "fail",
        }
    }
}

/// Structured result of an individual readiness probe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorCheck {
    pub name: String,
    pub status: CheckStatus,
    pub detail: String,
}

impl DoctorCheck {
    /// Serializes this check item to a JSON object string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"name\":\"{}\",\"status\":\"{}\",\"detail\":\"{}\"}}",
            escape_json(&self.name),
            self.status.as_str(),
            escape_json(&self.detail),
        )
    }
}

/// Aggregated host readiness report emitted by `inferprobe doctor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorReport {
    pub platform: String,
    pub passed: bool,
    pub checks: Vec<DoctorCheck>,
}

impl DoctorReport {
    /// Serializes the full readiness report to a single-line JSON string.
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.checks.iter().map(DoctorCheck::to_json).collect();
        format!(
            "{{\"platform\":\"{}\",\"passed\":{},\"checks\":[{}]}}",
            escape_json(&self.platform),
            self.passed,
            items.join(","),
        )
    }
}
