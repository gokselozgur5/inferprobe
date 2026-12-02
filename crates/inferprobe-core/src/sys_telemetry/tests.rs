//! Unit tests for Linux and POSIX/macOS telemetry parsers and sampler.

use super::linux_proc::{parse_proc_loadavg, parse_proc_meminfo, parse_proc_stat_cpu};
use super::linux_proc_pid::{parse_proc_stat_ticks, parse_proc_status};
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
