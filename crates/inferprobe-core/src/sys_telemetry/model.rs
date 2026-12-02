//! Data models for live system and process telemetry snapshots.

use crate::hw::HardwareSnapshot;
use crate::trace::escape_json;

/// Real-time host CPU, load, and memory telemetry.
#[derive(Debug, Clone, PartialEq)]
pub struct SystemTelemetry {
    pub cpu_cores: usize,
    pub cpu_util_pct: f64,
    pub load_avg_1m: f64,
    pub mem_used_mb: u64,
    pub mem_total_mb: u64,
}

/// Real-time target process resource telemetry.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessDetail {
    pub pid: u32,
    pub name: String,
    pub rss_kb: u64,
    pub cpu_pct: f64,
    pub threads: Option<u32>,
}

/// Combined live hardware, system, and process tick snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveSnapshot {
    pub tick: usize,
    pub elapsed_ms: u64,
    pub hardware: HardwareSnapshot,
    pub system: SystemTelemetry,
    pub process: ProcessDetail,
}

impl LiveSnapshot {
    /// Serializes the live tick snapshot to a single-line JSON string.
    pub fn to_json(&self) -> String {
        let (s, p) = (&self.system, &self.process);
        let th = p.threads.map_or("null".into(), |t| t.to_string());
        let sys = format!(
            "{{\"cpu_cores\":{},\"cpu_util_pct\":{:.2},\"load_avg_1m\":{:.2},\"mem_used_mb\":{},\"mem_total_mb\":{}}}",
            s.cpu_cores, s.cpu_util_pct, s.load_avg_1m, s.mem_used_mb, s.mem_total_mb
        );
        let pr = format!(
            "{{\"pid\":{},\"name\":\"{}\",\"rss_kb\":{},\"cpu_pct\":{:.2},\"threads\":{}}}",
            p.pid,
            escape_json(&p.name),
            p.rss_kb,
            p.cpu_pct,
            th
        );
        format!(
            "{{\"tick\":{},\"elapsed_ms\":{},\"hardware\":{},\"system\":{},\"process\":{}}}",
            self.tick,
            self.elapsed_ms,
            self.hardware.to_json(),
            sys,
            pr
        )
    }
}
