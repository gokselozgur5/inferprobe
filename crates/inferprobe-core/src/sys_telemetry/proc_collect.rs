//! Cross-platform live process telemetry collector.

use super::model::ProcessDetail;

/// Collects live RSS, CPU %, thread count, and name for `pid`.
pub fn collect_process_detail(
    pid: u32,
    cores: usize,
    delta_sys: Option<u64>,
    prev_proc: &mut Option<u64>,
) -> Result<ProcessDetail, String> {
    #[cfg(target_os = "linux")]
    return super::linux_collect::collect_linux_process(pid, cores, delta_sys, prev_proc);
    #[cfg(target_os = "macos")]
    {
        let _ = (cores, delta_sys, prev_proc);
        let pid_s = pid.to_string();
        let out = super::macos_collect::cmd_stdout("ps", &["-o", "rss=,%cpu=,comm=", "-p", &pid_s])
            .ok_or_else(|| format!("process {} not found", pid))?;
        let (rss_kb, cpu_pct, name) = super::ps_parser::parse_ps_proc_line(&out)
            .ok_or_else(|| format!("process {} not found", pid))?;
        Ok(ProcessDetail {
            pid,
            name,
            rss_kb,
            cpu_pct,
            threads: None,
        })
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (pid, cores, delta_sys, prev_proc);
        Err("process telemetry unsupported on this platform".into())
    }
}
