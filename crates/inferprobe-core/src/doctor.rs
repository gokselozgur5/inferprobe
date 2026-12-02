//! Host hardware, telemetry, and GPU tool readiness checks.

use crate::hw::HardwareSnapshot;
use crate::trace::escape_json;

/// Result of probing optional GPU CLI tooling on the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GpuToolProbe {
    NvidiaActive(String),
    NvidiaNoGpu,
    Unavailable,
}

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
    /// Creates a new readiness check entry.
    pub fn new(name: impl Into<String>, status: CheckStatus, detail: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            status,
            detail: detail.into(),
        }
    }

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

/// Evaluates GPU tooling availability with Apple Silicon and CPU fallbacks.
pub fn evaluate_gpu_check(hw: &HardwareSnapshot, gpu: &GpuToolProbe) -> DoctorCheck {
    let is_apple_silicon =
        hw.platform.starts_with("macos-aarch64") || hw.cpu_model.contains("Apple");
    let (status, detail) = match gpu {
        GpuToolProbe::NvidiaActive(info) => (CheckStatus::Pass, info.as_str()),
        GpuToolProbe::NvidiaNoGpu => (
            CheckStatus::Warn,
            "nvidia-smi present without active GPU; using CPU fallback",
        ),
        GpuToolProbe::Unavailable if is_apple_silicon => (
            CheckStatus::Warn,
            "nvidia-smi not found; Apple Silicon CPU fallback active",
        ),
        GpuToolProbe::Unavailable => (
            CheckStatus::Warn,
            "nvidia-smi not found; using CPU fallback",
        ),
    };
    DoctorCheck::new("gpu_tools", status, detail)
}
