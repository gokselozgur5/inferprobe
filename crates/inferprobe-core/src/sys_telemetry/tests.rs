//! Unit tests for Linux and POSIX/macOS telemetry parsers and sampler.

use super::linux_proc::{parse_proc_loadavg, parse_proc_meminfo, parse_proc_stat_cpu};
use super::linux_proc_pid::{parse_proc_stat_ticks, parse_proc_status};
use super::macos_sys::{parse_sysctl_loadavg, parse_vm_stat_used_mb};
use super::ps_parser::{parse_ps_cpu_sum, parse_ps_proc_line};
use super::sampler::LiveTelemetrySampler;
use crate::hw::collector::parse_proc_cpuinfo_model;

#[test]
fn test_linux_proc_sys_parsers() {
    let stat = "cpu  100 20 30 800 50 0 0 0 0 0\ncpu0 50 10 15 400 25 0 0 0 0 0\n";
    assert_eq!(parse_proc_stat_cpu(stat), Some((1000, 850)));
    assert_eq!(parse_proc_stat_cpu("bad"), None);

    let mem =
        "MemTotal:       16384000 kB\nMemFree:         2048000 kB\nMemAvailable:    8192000 kB\n";
    assert_eq!(parse_proc_meminfo(mem), Some((8000, 16000)));
    assert_eq!(parse_proc_loadavg("1.25 0.90 0.80 2/310 99\n"), Some(1.25));
    assert_eq!(parse_proc_loadavg("nan 0.0"), None);
}

#[test]
fn test_linux_proc_pid_and_cpuinfo_parsers() {
    let status = "Name:\tinferprobe\nVmRSS:\t   12480 kB\nThreads:\t4\n";
    assert_eq!(
        parse_proc_status(status),
        (Some("inferprobe".into()), Some(12480), Some(4))
    );

    let stat = "42 (my worker) S 1 42 42 0 -1 0 0 0 0 0 150 35 0 0 20 0 1 0 0 0";
    assert_eq!(parse_proc_stat_ticks(stat), Some(185));

    let cpuinfo = "processor\t: 0\nmodel name\t: AMD EPYC 7R13 Processor\n";
    assert_eq!(
        parse_proc_cpuinfo_model(cpuinfo),
        Some("AMD EPYC 7R13 Processor".into())
    );
}

#[test]
fn test_macos_and_ps_parsers() {
    let vm = "Mach Virtual Memory Statistics: (page size of 16384 bytes)\nPages active:  64.\nPages wired down:  64.\nPages occupied by compressor: 128.\n";
    assert_eq!(parse_vm_stat_used_mb(vm), Some(4));
    assert_eq!(parse_sysctl_loadavg("{ 4.25 3.56 4.10 }"), Some(4.25));
    assert_eq!(parse_ps_cpu_sum("40.0\n40.0\n", 4), Some(20.0));
    assert_eq!(
        parse_ps_proc_line("  2704   1.5 /usr/local/bin/inferprobe\n"),
        Some((2704, 1.5, "inferprobe".into()))
    );
}

#[test]
fn test_live_sampler_real_telemetry_and_json() {
    let mut sampler = LiveTelemetrySampler::new(std::process::id());
    let snap = sampler.sample_tick(0).expect("live tick");
    assert_eq!(snap.process.pid, std::process::id());
    assert!(snap.system.cpu_cores >= 1);
    assert!(snap.system.mem_total_mb > 0);
    assert!(snap.process.rss_kb > 0);
    let json = snap.to_json();
    assert!(json.contains("\"tick\":0") && json.contains("\"mem_total_mb\":"));
    let mut bad = LiveTelemetrySampler::new(999_999_999);
    assert!(bad.sample_tick(0).is_err());
}
