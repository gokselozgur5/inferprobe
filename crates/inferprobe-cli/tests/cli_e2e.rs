use std::process::Command;

#[test]
fn test_cli_bench_compare_flow() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp_dir = std::env::temp_dir();
    let base_out = tmp_dir.join("inferprobe_test_base.json");
    let curr_out = tmp_dir.join("inferprobe_test_curr.json");
    let trace_out = tmp_dir.join("inferprobe_test_trace.json");

    let status = Command::new(bin)
        .args([
            "bench",
            "--iterations",
            "10",
            "--out",
            base_out.to_str().unwrap(),
            "--chrome-trace",
            trace_out.to_str().unwrap(),
        ])
        .status()
        .expect("bench baseline");
    assert!(status.success());
    assert!(base_out.exists());
    assert!(trace_out.exists());

    let status = Command::new(bin)
        .args([
            "bench",
            "--iterations",
            "10",
            "--out",
            curr_out.to_str().unwrap(),
        ])
        .status()
        .expect("bench current");
    assert!(status.success());

    let status = Command::new(bin)
        .args([
            "compare",
            base_out.to_str().unwrap(),
            curr_out.to_str().unwrap(),
            "--max-p99-pct",
            "1000.0",
            "--max-mean-pct",
            "1000.0",
        ])
        .status()
        .expect("compare ok");
    assert!(status.success());

    let status = Command::new(bin)
        .args(["inspect", base_out.to_str().unwrap()])
        .status()
        .expect("inspect");
    assert!(status.success());
}

#[test]
fn test_cli_bench_cmd_json_and_gate() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let ok = Command::new(bin)
        .args(["bench", "--runs", "3", "--json", "--", "echo", "ok"])
        .output()
        .expect("bench json");
    assert!(ok.status.success());
    let out = String::from_utf8_lossy(&ok.stdout);
    assert!(out.contains("\"runs\":3") && out.contains("\"passed\":true"));

    let fail = Command::new(bin)
        .args([
            "bench",
            "--runs",
            "2",
            "--max-p99-ms",
            "0.0001",
            "--",
            "echo",
            "ok",
        ])
        .status()
        .expect("bench gate fail");
    assert_eq!(fail.code(), Some(1));
}

#[test]
fn test_cli_hud_live_telemetry_and_validation() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let json_out = Command::new(bin)
        .args(["hud", "--ticks", "2", "--interval-ms", "10", "--json"])
        .output()
        .expect("hud json");
    assert!(json_out.status.success());
    let json_str = String::from_utf8_lossy(&json_out.stdout);
    let lines: Vec<&str> = json_str.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("\"tick\":0") && lines[1].contains("\"tick\":1"));
    assert!(!lines[0].contains("\"rss_kb\":0") && lines[0].contains("\"mem_total_mb\":"));

    let hud_out = Command::new(bin)
        .args(["hud", "--ticks", "2", "--interval-ms", "10"])
        .output()
        .expect("hud text");
    assert!(hud_out.status.success());
    let text = String::from_utf8_lossy(&hud_out.stdout);
    assert!(text.contains("LIVE SYSTEM & PROCESS HUD (tick 1/2)"));
    assert!(text.contains("LIVE SYSTEM & PROCESS HUD (tick 2/2)"));
    assert!(text.contains("CPU:") && text.contains("MEM:") && text.contains("PID:"));

    let zero = Command::new(bin)
        .args(["hud", "--ticks", "0"])
        .status()
        .unwrap();
    assert!(!zero.success());
    let bad_pid = Command::new(bin)
        .args(["hud", "--pid", "99999999"])
        .status()
        .unwrap();
    assert!(!bad_pid.success());
}
