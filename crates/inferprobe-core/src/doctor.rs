//! Host hardware, telemetry, and GPU tool readiness checks.

use std::process::Command;

use crate::hw::{collect_host_hardware, HardwareSnapshot};
use crate::sys_telemetry::sys_collect::collect_system_telemetry;
use crate::sys_telemetry::SystemTelemetry;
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

    /// Formats a human-readable multi-line readiness summary.
    pub fn to_text(&self) -> String {
        let mut out = format!("inferprobe doctor (platform: {})\n", self.platform);
        let (mut warns, mut fails) = (0usize, 0usize);
        for c in &self.checks {
            match c.status {
                CheckStatus::Warn => warns += 1,
                CheckStatus::Fail => fails += 1,
                CheckStatus::Pass => {}
            }
            let tag = c.status.as_str().to_ascii_uppercase();
            out.push_str(&format!("[{tag}] {}: {}\n", c.name, c.detail));
        }
        let summary = if self.passed { "READY" } else { "FAILED" };
        out.push_str(&format!(
            "STATUS: {summary} ({fails} failed, {warns} warnings)\n"
        ));
        out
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

/// Evaluates hardware, memory, system telemetry, and GPU checks.
pub fn evaluate_doctor_checks(
    hw: &HardwareSnapshot,
    sys: &SystemTelemetry,
    gpu: &GpuToolProbe,
    missing_procfs: &[&str],
) -> DoctorReport {
    let hw_ok = !hw.cpu_model.trim().is_empty();
    let hw_c = DoctorCheck::new(
        "host_hardware",
        if hw_ok {
            CheckStatus::Pass
        } else {
            CheckStatus::Fail
        },
        if hw_ok {
            format!(
                "platform={} cpu={} cores={}",
                hw.platform, hw.cpu_model, sys.cpu_cores
            )
        } else {
            "unable to detect CPU model".into()
        },
    );
    let mem_c = DoctorCheck::new(
        "memory",
        if sys.mem_total_mb > 0 {
            CheckStatus::Pass
        } else {
            CheckStatus::Fail
        },
        if sys.mem_total_mb > 0 {
            format!("used={}MB total={}MB", sys.mem_used_mb, sys.mem_total_mb)
        } else {
            "total memory reported as 0 MB".into()
        },
    );
    let supported = hw.platform.starts_with("linux-") || hw.platform.starts_with("macos-");
    let tel_c = if !missing_procfs.is_empty() {
        let joined = missing_procfs.join(", ");
        DoctorCheck::new(
            "sys_telemetry",
            CheckStatus::Fail,
            format!("missing procfs: {joined}"),
        )
    } else if sys.cpu_cores > 0 && supported {
        let msg = format!(
            "cores={} cpu_util={:.1}% load_1m={:.2}",
            sys.cpu_cores, sys.cpu_util_pct, sys.load_avg_1m
        );
        DoctorCheck::new("sys_telemetry", CheckStatus::Pass, msg)
    } else {
        DoctorCheck::new(
            "sys_telemetry",
            CheckStatus::Warn,
            format!("limited telemetry on {}", hw.platform),
        )
    };
    let checks = vec![hw_c, mem_c, tel_c, evaluate_gpu_check(hw, gpu)];
    let passed = !checks.iter().any(|c| c.status == CheckStatus::Fail);
    DoctorReport {
        platform: hw.platform.clone(),
        passed,
        checks,
    }
}

/// Collects live host hardware, system telemetry, and GPU readiness checks.
pub fn collect_doctor_report() -> DoctorReport {
    let hw = collect_host_hardware();
    let mut prev = None;
    let (sys, _) = collect_system_telemetry(&mut prev);
    let gpu = probe_gpu_tool(&hw);
    let missing = missing_procfs_paths();
    evaluate_doctor_checks(&hw, &sys, &gpu, &missing)
}

fn probe_gpu_tool(hw: &HardwareSnapshot) -> GpuToolProbe {
    if let Some(name) = &hw.gpu_name {
        let vram = hw
            .vram_total_mb
            .map_or_else(String::new, |mb| format!(" ({mb} MB VRAM)"));
        return GpuToolProbe::NvidiaActive(format!("nvidia-smi active: {name}{vram}"));
    }
    match Command::new("nvidia-smi").arg("-L").output() {
        Ok(_) => GpuToolProbe::NvidiaNoGpu,
        Err(_) => GpuToolProbe::Unavailable,
    }
}

fn missing_procfs_paths() -> Vec<&'static str> {
    #[cfg(target_os = "linux")]
    {
        ["/proc/stat", "/proc/loadavg", "/proc/meminfo"]
            .into_iter()
            .filter(|p| std::fs::read_to_string(p).is_err())
            .collect()
    }
    #[cfg(not(target_os = "linux"))]
    {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hw(platform: &str, cpu: &str) -> HardwareSnapshot {
        HardwareSnapshot::new(platform, cpu, None, None, None, None, None, None)
    }

    fn sys(cores: usize, mem_total_mb: u64) -> SystemTelemetry {
        SystemTelemetry {
            cpu_cores: cores,
            cpu_util_pct: 12.5,
            load_avg_1m: 0.75,
            mem_used_mb: 512,
            mem_total_mb,
        }
    }

    #[test]
    fn test_doctor_gpu_and_platform_variants() {
        let nv = evaluate_doctor_checks(
            &hw("linux-x86_64", "EPYC"),
            &sys(8, 16384),
            &GpuToolProbe::NvidiaActive("RTX 4090".into()),
            &[],
        );
        assert!(nv.passed && nv.checks.iter().all(|c| c.status == CheckStatus::Pass));
        let mac = evaluate_doctor_checks(
            &hw("macos-aarch64", "Apple M3"),
            &sys(8, 16384),
            &GpuToolProbe::Unavailable,
            &[],
        );
        assert!(
            mac.passed
                && mac.checks[3].status == CheckStatus::Warn
                && mac.checks[3].detail.contains("Apple Silicon")
        );
        let cpu = evaluate_doctor_checks(
            &hw("linux-x86_64", "Xeon"),
            &sys(4, 4096),
            &GpuToolProbe::Unavailable,
            &[],
        );
        assert!(
            cpu.passed
                && cpu.checks[3].status == CheckStatus::Warn
                && cpu.checks[3].detail.contains("CPU fallback")
        );
    }

    #[test]
    fn test_doctor_failures_and_json_serialization() {
        let rep = evaluate_doctor_checks(
            &hw("linux-\"edge\"", ""),
            &sys(0, 0),
            &GpuToolProbe::NvidiaNoGpu,
            &["/proc/stat"],
        );
        assert!(!rep.passed && rep.checks[0].status == CheckStatus::Fail);
        assert_eq!(rep.checks[1].status, CheckStatus::Fail);
        assert_eq!(rep.checks[2].status, CheckStatus::Fail);
        assert_eq!(rep.checks[3].status, CheckStatus::Warn);
        let j = rep.to_json();
        assert!(
            j.contains(r#""platform":"linux-\"edge\"""#)
                && j.contains(r#""passed":false"#)
                && j.contains(r#""status":"fail""#)
        );
        let txt = rep.to_text();
        assert!(
            txt.contains("[FAIL] host_hardware:")
                && txt.contains("STATUS: FAILED (3 failed, 1 warnings)")
        );
    }

    #[test]
    fn test_collect_doctor_report_live_host() {
        let rep = collect_doctor_report();
        let names: Vec<&str> = rep.checks.iter().map(|c| c.name.as_str()).collect();
        assert!(rep.passed && names == ["host_hardware", "memory", "sys_telemetry", "gpu_tools"]);
    }
}
