//! Stateful live telemetry sampler across HUD refresh ticks.

use super::model::LiveSnapshot;
use super::proc_collect::collect_process_detail;
use super::sys_collect::{collect_system_telemetry, seed_telemetry_baselines};
use crate::hw::collect_host_hardware;
use std::time::Instant;

/// Stateful sampler tracking host and process deltas across ticks.
pub struct LiveTelemetrySampler {
    start: Instant,
    target_pid: u32,
    prev_cpu: Option<(u64, u64)>,
    prev_proc_ticks: Option<u64>,
}

impl LiveTelemetrySampler {
    /// Creates a new live telemetry sampler targeting `target_pid`.
    pub fn new(target_pid: u32) -> Self {
        let (prev_cpu, prev_proc_ticks) = seed_telemetry_baselines(target_pid);
        Self {
            start: Instant::now(),
            target_pid,
            prev_cpu,
            prev_proc_ticks,
        }
    }

    /// Samples one live tick snapshot of hardware, system, and process telemetry.
    pub fn sample_tick(&mut self, tick: usize) -> Result<LiveSnapshot, String> {
        #[cfg(target_os = "linux")]
        if tick == 0 && self.start.elapsed() < std::time::Duration::from_millis(20) {
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        let (system, delta_sys) = collect_system_telemetry(&mut self.prev_cpu);
        let (pid, cores) = (self.target_pid, system.cpu_cores);
        let process = collect_process_detail(pid, cores, delta_sys, &mut self.prev_proc_ticks)?;
        let elapsed_ms = self.start.elapsed().as_millis() as u64;
        let hardware = collect_host_hardware();
        Ok(LiveSnapshot {
            tick,
            elapsed_ms,
            hardware,
            system,
            process,
        })
    }
}
