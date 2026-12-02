//! Data models for live system and process telemetry snapshots.

use crate::hw::HardwareSnapshot;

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
