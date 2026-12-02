//! macOS live host system telemetry collector.

use super::macos_sys::{parse_sysctl_loadavg, parse_vm_stat_used_mb};
use super::model::SystemTelemetry;
use super::ps_parser::parse_ps_cpu_sum;
use std::process::Command;

#[allow(dead_code)]
pub(crate) fn cmd_stdout(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd).args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Collects live CPU util, 1m load, and memory usage on macOS.
pub fn collect_macos_system(cores: usize) -> SystemTelemetry {
    let util = cmd_stdout("ps", &["-A", "-o", "%cpu="])
        .and_then(|s| parse_ps_cpu_sum(&s, cores))
        .unwrap_or(0.0);
    let load = cmd_stdout("sysctl", &["-n", "vm.loadavg"])
        .and_then(|s| parse_sysctl_loadavg(&s))
        .unwrap_or(0.0);
    let total = cmd_stdout("sysctl", &["-n", "hw.memsize"])
        .and_then(|s| s.trim().parse::<u64>().ok())
        .map_or(0, |b| b / (1024 * 1024));
    let used = cmd_stdout("vm_stat", &[])
        .and_then(|s| parse_vm_stat_used_mb(&s))
        .unwrap_or(0)
        .min(total);
    SystemTelemetry {
        cpu_cores: cores,
        cpu_util_pct: util,
        load_avg_1m: load,
        mem_used_mb: used,
        mem_total_mb: total,
    }
}
