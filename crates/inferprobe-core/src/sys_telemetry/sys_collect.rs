//! Cross-platform live host system telemetry dispatcher.

use super::model::SystemTelemetry;

/// Samples host CPU cores, CPU utilization, 1m load average, and memory usage.
/// Returns Linux total CPU jiffies delta when available.
pub fn collect_system_telemetry(
    prev_cpu: &mut Option<(u64, u64)>,
) -> (SystemTelemetry, Option<u64>) {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    #[cfg(target_os = "linux")]
    return super::linux_collect::collect_linux_system(cores, prev_cpu);
    #[cfg(target_os = "macos")]
    {
        let _ = prev_cpu;
        (super::macos_collect::collect_macos_system(cores), None)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = prev_cpu;
        let s = SystemTelemetry {
            cpu_cores: cores,
            cpu_util_pct: 0.0,
            load_avg_1m: 0.0,
            mem_used_mb: 0,
            mem_total_mb: 0,
        };
        (s, None)
    }
}

/// Captures initial CPU/process tick baselines on Linux when supported.
pub fn seed_telemetry_baselines(pid: u32) -> (Option<(u64, u64)>, Option<u64>) {
    #[cfg(target_os = "linux")]
    return super::linux_collect::seed_linux_baselines(pid);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = pid;
        (None, None)
    }
}
