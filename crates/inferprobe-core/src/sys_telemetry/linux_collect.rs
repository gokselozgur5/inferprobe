//! Linux procfs live host system telemetry collector.

use super::linux_proc::{parse_proc_loadavg, parse_proc_meminfo, parse_proc_stat_cpu};
use super::linux_proc_pid::{parse_proc_stat_ticks, parse_proc_status};
use super::model::{ProcessDetail, SystemTelemetry};
use std::fs;

/// Collects live CPU util, 1m load, and memory usage from `/proc`.
/// Also returns total CPU jiffies delta since `prev_cpu`.
pub fn collect_linux_system(
    cores: usize,
    prev_cpu: &mut Option<(u64, u64)>,
) -> (SystemTelemetry, Option<u64>) {
    if prev_cpu.is_none() {
        *prev_cpu = fs::read_to_string("/proc/stat")
            .ok()
            .and_then(|s| parse_proc_stat_cpu(&s));
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    let cur = fs::read_to_string("/proc/stat")
        .ok()
        .and_then(|s| parse_proc_stat_cpu(&s));
    let (mut util, mut d_tot) = (0.0, 0u64);
    if let (Some((pt, pi)), Some((ct, ci))) = (*prev_cpu, cur) {
        d_tot = ct.saturating_sub(pt);
        let d_idle = ci.saturating_sub(pi);
        if d_tot > 0 {
            let busy = d_tot.saturating_sub(d_idle) as f64;
            util = ((busy / d_tot as f64) * 100.0).clamp(0.0, 100.0);
        }
    }
    *prev_cpu = cur;
    let load = fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| parse_proc_loadavg(&s))
        .unwrap_or(0.0);
    let (used, total) = fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|s| parse_proc_meminfo(&s))
        .unwrap_or((0, 0));
    let sys = SystemTelemetry {
        cpu_cores: cores,
        cpu_util_pct: util,
        load_avg_1m: load,
        mem_used_mb: used,
        mem_total_mb: total,
    };
    (sys, Some(d_tot))
}

/// Collects live RSS, CPU %, thread count, and name for `pid` from `/proc`.
pub fn collect_linux_process(
    pid: u32,
    cores: usize,
    delta_sys: Option<u64>,
    prev_proc_ticks: &mut Option<u64>,
) -> Result<ProcessDetail, String> {
    let status = fs::read_to_string(format!("/proc/{}/status", pid))
        .map_err(|_| format!("process {} not found", pid))?;
    let (name_opt, rss_opt, threads) = parse_proc_status(&status);
    let name = name_opt.unwrap_or_else(|| "unknown".into());
    let cur = fs::read_to_string(format!("/proc/{}/stat", pid))
        .ok()
        .and_then(|s| parse_proc_stat_ticks(&s));
    let cpu_pct = match (*prev_proc_ticks, cur, delta_sys) {
        (Some(pt), Some(ct), Some(d)) if d > 0 => {
            (ct.saturating_sub(pt) as f64 / d as f64) * 100.0 * (cores.max(1) as f64)
        }
        _ => 0.0,
    };
    *prev_proc_ticks = cur;
    Ok(ProcessDetail {
        pid,
        name,
        rss_kb: rss_opt.unwrap_or(0),
        cpu_pct,
        threads,
    })
}

/// Captures initial `/proc/stat` and `/proc/<pid>/stat` tick baselines.
pub fn seed_linux_baselines(pid: u32) -> (Option<(u64, u64)>, Option<u64>) {
    let cpu = fs::read_to_string("/proc/stat")
        .ok()
        .and_then(|s| parse_proc_stat_cpu(&s));
    let proc_t = fs::read_to_string(format!("/proc/{}/stat", pid))
        .ok()
        .and_then(|s| parse_proc_stat_ticks(&s));
    (cpu, proc_t)
}
