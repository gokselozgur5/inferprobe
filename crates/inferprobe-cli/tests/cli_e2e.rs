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

#[test]
fn test_cli_compare_bench_json_ci_gate_and_validation() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let bench = Command::new(bin)
        .args(["bench", "--runs", "2", "--json", "--", "echo", "ok"])
        .output()
        .expect("bench json");
    assert!(bench.status.success());
    let base = std::env::temp_dir().join("inferprobe_cmp_base.json");
    let cand_ok = std::env::temp_dir().join("inferprobe_cmp_ok.json");
    let cand_bad = std::env::temp_dir().join("inferprobe_cmp_bad.json");
    std::fs::write(&base, &bench.stdout).unwrap();
    std::fs::write(&cand_ok, &bench.stdout).unwrap();
    std::fs::write(
        &cand_bad,
        r#"{"runs":2,"p50_ms":100.0,"p95_ms":200.0,"p99_ms":500.0,"rss_kb":2048,"passed":true}"#,
    )
    .unwrap();
    let pass = Command::new(bin)
        .args([
            "compare",
            base.to_str().unwrap(),
            cand_ok.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(pass.status.success());
    let pass_s = String::from_utf8_lossy(&pass.stdout);
    assert!(pass_s.contains("\"passed\":true") && pass_s.contains("\"p50_delta_pct\":0.00"));
    let fail = Command::new(bin)
        .args([
            "compare",
            base.to_str().unwrap(),
            cand_bad.to_str().unwrap(),
            "--max-regression-pct",
            "10.0",
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(fail.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&fail.stdout).contains("\"passed\":false"));
    for bad_args in [
        &["compare", "missing.json"][..],
        &[
            "compare",
            base.to_str().unwrap(),
            cand_ok.to_str().unwrap(),
            "--bogus",
        ],
    ] {
        assert_eq!(
            Command::new(bin).args(bad_args).status().unwrap().code(),
            Some(1)
        );
    }
    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout).contains("--max-regression-pct P] [--json]"));
}

#[test]
fn test_cli_doctor_json_text_help_and_validation() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let text_out = Command::new(bin)
        .arg("doctor")
        .output()
        .expect("doctor text");
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains("inferprobe doctor (platform:") && text.contains("STATUS: READY"));
    for label in [
        "[PASS] host_hardware:",
        "[PASS] memory:",
        "[PASS] sys_telemetry:",
        "gpu_tools:",
    ] {
        assert!(text.contains(label), "missing {label} in {text}");
    }

    let json_out = Command::new(bin)
        .args(["doctor", "--json"])
        .output()
        .expect("doctor json");
    assert!(json_out.status.success());
    let json = String::from_utf8_lossy(&json_out.stdout);
    assert!(
        json.contains("\"platform\":")
            && json.contains("\"passed\":true")
            && json.contains("\"checks\":[")
    );
    for check in [
        "\"name\":\"host_hardware\"",
        "\"name\":\"memory\"",
        "\"name\":\"sys_telemetry\"",
        "\"name\":\"gpu_tools\"",
    ] {
        assert!(json.contains(check), "missing {check} in {json}");
    }

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout).contains("inferprobe doctor [--json]"));
    for bad in [
        &["doctor", "--bogus"][..],
        &["doctor", "--json", "--json"],
        &["doctor", "extra"],
    ] {
        assert_eq!(
            Command::new(bin).args(bad).status().unwrap().code(),
            Some(1)
        );
    }
}

#[test]
fn test_cli_stats_array_object_json_help_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let arr = tmp.join("inferprobe_stats_arr.json");
    let obj = tmp.join("inferprobe_stats_obj.json");
    let empty = tmp.join("inferprobe_stats_empty.json");
    let bad_json = tmp.join("inferprobe_stats_bad.json");
    std::fs::write(&arr, "[1.0, 2.0, 3.0, 4.0, 5.0]").unwrap();
    std::fs::write(&obj, r#"{"tag":"bench","samples_ms":[10.0,20.0,30.0]}"#).unwrap();
    std::fs::write(&empty, "[]").unwrap();
    std::fs::write(&bad_json, "{bad").unwrap();

    let text_out = Command::new(bin)
        .args(["stats", arr.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(
        text.contains("count=5")
            && text.contains("p50=3.000ms")
            && text.contains("histogram:\n")
            && text.contains('#')
    );

    let json_out = Command::new(bin)
        .args(["stats", obj.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    let json = String::from_utf8_lossy(&json_out.stdout);
    assert!(
        json.contains("\"count\":3")
            && json.contains("\"p50_ms\":20.000")
            && json.contains("\"buckets\":[")
    );

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(
        String::from_utf8_lossy(&help.stdout).contains("inferprobe stats <input.json> [--json]")
    );

    for bad_args in [
        &["stats", arr.to_str().unwrap(), "--bogus"][..],
        &["stats", arr.to_str().unwrap(), "extra.json"],
        &["stats", "does_not_exist_16.json"],
        &["stats", empty.to_str().unwrap()],
        &["stats", bad_json.to_str().unwrap()],
    ] {
        assert_eq!(
            Command::new(bin).args(bad_args).status().unwrap().code(),
            Some(1)
        );
    }
    let _ = [arr, obj, empty, bad_json]
        .iter()
        .map(std::fs::remove_file)
        .count();
}

#[test]
fn test_cli_budget_pass_text_json_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let bench_rep = tmp.join("inferprobe_budget_bench.json");
    let trace_rep = tmp.join("inferprobe_budget_trace.json");

    let bench = Command::new(bin)
        .args(["bench", "--runs", "2", "--json", "--", "echo", "ok"])
        .output()
        .unwrap();
    assert!(bench.status.success());
    std::fs::write(&bench_rep, &bench.stdout).unwrap();
    std::fs::write(
        &trace_rep,
        r#"{"spans":[{"name":"inf","stage":"gpu","start_us":0,"duration_us":2000,"rss_kb":32768}]}"#,
    )
    .unwrap();

    let text_out = Command::new(bin)
        .args([
            "budget",
            bench_rep.to_str().unwrap(),
            "--max-p50-ms",
            "5000",
            "--max-p95-ms",
            "5000",
            "--max-p99-ms",
            "5000",
            "--max-rss-mb",
            "4096",
        ])
        .output()
        .unwrap();
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(
        text.contains("[PASS] p50_ms:")
            && text.contains("STATUS: PASSED (4/4 checks passed, 0 failed)")
    );

    let json_out = Command::new(bin)
        .args([
            "budget",
            trace_rep.to_str().unwrap(),
            "--max-p99-ms",
            "10",
            "--max-rss-mb",
            "64",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    let json = String::from_utf8_lossy(&json_out.stdout);
    assert!(json.contains("\"passed\":true") && json.contains("\"metric\":\"rss_mb\""));

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout).contains("inferprobe budget <report.json>"));
    let _ = [bench_rep, trace_rep]
        .iter()
        .map(std::fs::remove_file)
        .count();
}

#[test]
fn test_cli_budget_breach_missing_rss_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let breach_rep = tmp.join("inferprobe_budget_breach.json");
    let no_rss_rep = tmp.join("inferprobe_budget_norss.json");
    let bad_rep = tmp.join("inferprobe_budget_bad.json");
    std::fs::write(
        &breach_rep,
        r#"{"runs":2,"p50_ms":4.0,"p95_ms":8.0,"p99_ms":15.0,"rss_kb":65536}"#,
    )
    .unwrap();
    std::fs::write(&no_rss_rep, r#"{"p50_ms":1.0,"p95_ms":2.0,"p99_ms":3.0}"#).unwrap();
    std::fs::write(&bad_rep, "{bad").unwrap();

    let breach = Command::new(bin)
        .args([
            "budget",
            breach_rep.to_str().unwrap(),
            "--max-p99-ms",
            "10",
            "--max-rss-mb",
            "32",
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(breach.status.code(), Some(1));
    let b_json = String::from_utf8_lossy(&breach.stdout);
    assert!(b_json.contains("\"passed\":false") && b_json.contains("64.0000"));

    let missing_rss = Command::new(bin)
        .args([
            "budget",
            no_rss_rep.to_str().unwrap(),
            "--max-rss-mb",
            "64",
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(missing_rss.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing_rss.stdout).contains("\"actual\":null"));

    for bad_args in [
        &["budget", breach_rep.to_str().unwrap()][..],
        &[
            "budget",
            breach_rep.to_str().unwrap(),
            "--max-p99-ms",
            "10",
            "--bogus",
        ],
        &["budget", "missing_budget_18.json", "--max-p99-ms", "10"],
        &["budget", bad_rep.to_str().unwrap(), "--max-p99-ms", "10"],
    ] {
        assert_eq!(
            Command::new(bin).args(bad_args).status().unwrap().code(),
            Some(1)
        );
    }
    let _ = [breach_rep, no_rss_rep, bad_rep]
        .iter()
        .map(std::fs::remove_file)
        .count();
}

#[test]
fn test_cli_top_text_json_ndjson_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let trace = tmp.join("inferprobe_top_trace.json");
    let ndjson = tmp.join("inferprobe_top_spans.ndjson");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":1500},{"name":"matmul","stage":"gpu","start_us":1500,"duration_us":6000,"device":"gpu:0","rss_kb":8192},{"name":"post","stage":"out","start_us":7500,"duration_us":2500,"rss_kb":4096}]}"#,
    )
    .unwrap();
    std::fs::write(
        &ndjson,
        "{\"name\":\"a\",\"stage\":\"s\",\"start_us\":0,\"duration_us\":1000}\n{\"name\":\"b\",\"stage\":\"s\",\"start_us\":1000,\"duration_us\":3000,\"rss_kb\":2048}\n",
    )
    .unwrap();

    let text_out = Command::new(bin)
        .args(["top", trace.to_str().unwrap(), "--limit", "2"])
        .output()
        .unwrap();
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains("inferprobe top (showing 2/3 spans, total=10.000ms)"));
    assert!(text.contains("#1      6.000ms ( 60.0%) matmul [stage=gpu, device=gpu:0, rss=8192kb]"));
    assert!(text.contains("#2      2.500ms ( 25.0%) post [stage=out, device=cpu, rss=4096kb]"));
    assert!(!text.contains("#3"));

    let json_out = Command::new(bin)
        .args(["top", ndjson.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    let json = String::from_utf8_lossy(&json_out.stdout);
    assert!(json.contains("\"total_spans\":2,\"limit\":10,\"total_duration_ms\":4.000"));
    assert!(json.contains("\"name\":\"b\"") && json.contains("\"rss_kb\":2048"));
    assert!(json.contains("\"name\":\"a\"") && json.contains("\"rss_kb\":null"));

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout)
        .contains("inferprobe top <trace.json> [--limit N] [--json]"));
    let _ = [trace, ndjson].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_top_tie_break_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let chrome = tmp.join("inferprobe_top_chrome.json");
    let empty = tmp.join("inferprobe_top_empty.json");
    let bad = tmp.join("inferprobe_top_bad.json");
    std::fs::write(
        &chrome,
        r#"{"traceEvents":[{"name":"beta","cat":"c","ph":"X","ts":0,"dur":2000},{"name":"alpha","cat":"c","ph":"X","ts":2000,"dur":2000},{"name":"alpha","cat":"c","ph":"X","ts":4000,"dur":2000}]}"#,
    )
    .unwrap();
    std::fs::write(&empty, r#"{"spans":[]}"#).unwrap();
    std::fs::write(&bad, "{bad").unwrap();

    let out = Command::new(bin)
        .args(["top", chrome.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let json = String::from_utf8_lossy(&out.stdout);
    let pos_a1 = json
        .find("\"rank\":1,\"index\":1,\"name\":\"alpha\"")
        .unwrap();
    let pos_a2 = json
        .find("\"rank\":2,\"index\":2,\"name\":\"alpha\"")
        .unwrap();
    let pos_b = json
        .find("\"rank\":3,\"index\":0,\"name\":\"beta\"")
        .unwrap();
    assert!(pos_a1 < pos_a2 && pos_a2 < pos_b);

    for bad_args in [
        &["top", "missing_top_20.json"][..],
        &["top", empty.to_str().unwrap()],
        &["top", bad.to_str().unwrap()],
        &["top", chrome.to_str().unwrap(), "--limit", "0"],
        &["top", chrome.to_str().unwrap(), "--bogus"],
    ] {
        assert_eq!(
            Command::new(bin).args(bad_args).status().unwrap().code(),
            Some(1)
        );
    }
    let _ = [chrome, empty, bad]
        .iter()
        .map(std::fs::remove_file)
        .count();
}

#[test]
fn test_cli_diff_traces_text_json_ndjson_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let base = tmp.join("inferprobe_diff_base.json");
    let cand = tmp.join("inferprobe_diff_cand.ndjson");
    std::fs::write(
        &base,
        r#"{"spans":[{"name":"matmul","stage":"gpu","start_us":0,"duration_us":2000},{"name":"matmul","stage":"gpu","start_us":2000,"duration_us":4000},{"name":"prep","stage":"in","start_us":6000,"duration_us":1000}]}"#,
    )
    .unwrap();
    std::fs::write(
        &cand,
        "{\"name\":\"matmul\",\"stage\":\"gpu\",\"start_us\":0,\"duration_us\":9000}\n{\"name\":\"post\",\"stage\":\"out\",\"start_us\":9000,\"duration_us\":2000}\n",
    )
    .unwrap();

    let text_out = Command::new(bin)
        .args([
            "diff-traces",
            base.to_str().unwrap(),
            cand.to_str().unwrap(),
            "--limit",
            "2",
        ])
        .output()
        .unwrap();
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains("inferprobe diff-traces (showing 2/3 span names, baseline=7.000ms [3 spans] -> candidate=11.000ms [2 spans], delta=+4.000ms (+57.14%))"));
    assert!(
        text.contains("#1     +3.000ms (+50.00%) matmul [base=6.000ms (2x), cand=9.000ms (1x)]")
    );
    assert!(text.contains("#2     +2.000ms (    n/a) post [base=0.000ms (0x), cand=2.000ms (1x)]"));
    assert!(!text.contains("#3"));

    let json_out = Command::new(bin)
        .args([
            "diff-traces",
            base.to_str().unwrap(),
            cand.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    let json = String::from_utf8_lossy(&json_out.stdout);
    assert!(json.contains(
        "\"baseline_spans\":3,\"candidate_spans\":2,\"unique_span_names\":3,\"limit\":10"
    ));
    assert!(json.contains("\"name\":\"matmul\",\"baseline_ms\":6.000,\"candidate_ms\":9.000,\"delta_ms\":3.000,\"delta_pct\":50.00"));
    assert!(json.contains("\"name\":\"post\"") && json.contains("\"delta_pct\":null"));

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout)
        .contains("inferprobe diff-traces <baseline.json> <candidate.json> [--limit N] [--json]"));
    let _ = [base, cand].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_diff_traces_tie_break_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let base = tmp.join("inferprobe_diff_chrome_b.json");
    let cand = tmp.join("inferprobe_diff_chrome_c.json");
    let empty = tmp.join("inferprobe_diff_empty.json");
    let bad = tmp.join("inferprobe_diff_bad.json");
    std::fs::write(&base, r#"{"traceEvents":[{"name":"beta","cat":"c","ph":"X","ts":0,"dur":2000},{"name":"alpha","cat":"c","ph":"X","ts":2000,"dur":5000}]}"#).unwrap();
    std::fs::write(&cand, r#"{"traceEvents":[{"name":"beta","cat":"c","ph":"X","ts":0,"dur":4000},{"name":"alpha","cat":"c","ph":"X","ts":4000,"dur":3000}]}"#).unwrap();
    std::fs::write(&empty, r#"{"spans":[]}"#).unwrap();
    std::fs::write(&bad, "{bad").unwrap();

    let out = Command::new(bin)
        .args([
            "diff-traces",
            base.to_str().unwrap(),
            cand.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let json = String::from_utf8_lossy(&out.stdout);
    let pos_a = json.find("\"rank\":1,\"name\":\"alpha\"").unwrap();
    let pos_b = json.find("\"rank\":2,\"name\":\"beta\"").unwrap();
    assert!(
        pos_a < pos_b
            && json.contains("\"delta_ms\":-2.000")
            && json.contains("\"delta_ms\":2.000")
    );

    for bad_args in [
        &[
            "diff-traces",
            "missing_base_22.json",
            cand.to_str().unwrap(),
        ][..],
        &[
            "diff-traces",
            base.to_str().unwrap(),
            "missing_cand_22.json",
        ],
        &[
            "diff-traces",
            empty.to_str().unwrap(),
            cand.to_str().unwrap(),
        ],
        &[
            "diff-traces",
            base.to_str().unwrap(),
            empty.to_str().unwrap(),
        ],
        &["diff-traces", bad.to_str().unwrap(), cand.to_str().unwrap()],
        &[
            "diff-traces",
            base.to_str().unwrap(),
            cand.to_str().unwrap(),
            "--limit",
            "0",
        ],
        &[
            "diff-traces",
            base.to_str().unwrap(),
            cand.to_str().unwrap(),
            "--bogus",
        ],
    ] {
        assert_eq!(
            Command::new(bin).args(bad_args).status().unwrap().code(),
            Some(1)
        );
    }
    let _ = [base, cand, empty, bad]
        .iter()
        .map(std::fs::remove_file)
        .count();
}

#[test]
fn test_cli_check_trace_pass_text_json_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let trace = tmp.join("inferprobe_check_pass.json");
    let ndjson = tmp.join("inferprobe_check_pass.ndjson");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":1500,"rss_kb":8192},{"name":"infer","stage":"gpu","start_us":1500,"duration_us":3000,"rss_kb":16384}]}"#,
    )
    .unwrap();
    std::fs::write(
        &ndjson,
        "{\"name\":\"a\",\"stage\":\"s\",\"start_us\":0,\"duration_us\":2000,\"rss_kb\":4096}\n",
    )
    .unwrap();

    let text_out = Command::new(bin)
        .args([
            "check-trace",
            trace.to_str().unwrap(),
            "--max-span-ms",
            "5.0",
            "--max-rss-mb",
            "32",
        ])
        .output()
        .unwrap();
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains("inferprobe check-trace (spans=2, violations=0)"));
    assert!(text.contains("STATUS: PASSED (0/2 spans violated)"));

    let json_out = Command::new(bin)
        .args([
            "check-trace",
            ndjson.to_str().unwrap(),
            "--max-span-ms",
            "2.0",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    let json = String::from_utf8_lossy(&json_out.stdout);
    assert!(json.contains("\"passed\":true,\"total_spans\":1,\"violation_count\":0"));
    assert!(json.contains("\"max_span_ms\":2.000,\"max_rss_mb\":null,\"violations\":[]"));

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout).contains(
        "inferprobe check-trace <trace.json> [--max-span-ms X] [--max-rss-mb M] [--json]"
    ));
    let _ = [trace, ndjson].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_trace_violations_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let chrome = tmp.join("inferprobe_check_chrome.json");
    let empty = tmp.join("inferprobe_check_empty.json");
    let bad = tmp.join("inferprobe_check_bad.json");
    std::fs::write(
        &chrome,
        r#"{"traceEvents":[{"name":"ok","cat":"c","ph":"X","ts":0,"dur":2000,"args":{"rss_kb":4096}},{"name":"slow","cat":"c","ph":"X","ts":2000,"dur":8000,"args":{"rss_kb":4096}},{"name":"mem","cat":"c","ph":"X","ts":10000,"dur":1000,"args":{"rss_kb":65536}}]}"#,
    )
    .unwrap();
    std::fs::write(&empty, r#"{"spans":[]}"#).unwrap();
    std::fs::write(&bad, "{bad").unwrap();

    let fail_json = Command::new(bin)
        .args([
            "check-trace",
            chrome.to_str().unwrap(),
            "--max-span-ms",
            "5",
            "--max-rss-mb",
            "32",
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(fail_json.status.code(), Some(1));
    let json = String::from_utf8_lossy(&fail_json.stdout);
    assert!(json.contains("\"passed\":false,\"total_spans\":3,\"violation_count\":2"));
    assert!(json.contains("\"name\":\"slow\"") && json.contains("\"name\":\"mem\""));

    let fail_text = Command::new(bin)
        .args([
            "check-trace",
            chrome.to_str().unwrap(),
            "--max-rss-mb",
            "32",
        ])
        .output()
        .unwrap();
    assert_eq!(fail_text.status.code(), Some(1));
    let text = String::from_utf8_lossy(&fail_text.stdout);
    assert!(text.contains("[FAIL] #2 mem") && text.contains("STATUS: FAILED (1/3 spans violated)"));

    for bad_args in [
        &["check-trace", "missing_check_24.json", "--max-span-ms", "5"][..],
        &["check-trace", empty.to_str().unwrap(), "--max-span-ms", "5"],
        &["check-trace", bad.to_str().unwrap(), "--max-span-ms", "5"],
        &["check-trace", chrome.to_str().unwrap()],
        &[
            "check-trace",
            chrome.to_str().unwrap(),
            "--max-span-ms",
            "-1",
        ],
        &[
            "check-trace",
            chrome.to_str().unwrap(),
            "--max-rss-mb",
            "NaN",
        ],
        &[
            "check-trace",
            chrome.to_str().unwrap(),
            "--max-span-ms",
            "5",
            "--bogus",
        ],
    ] {
        assert_eq!(
            Command::new(bin).args(bad_args).status().unwrap().code(),
            Some(1)
        );
    }
    let _ = [chrome, empty, bad]
        .iter()
        .map(std::fs::remove_file)
        .count();
}

#[test]
fn test_cli_merge_traces_out_json_summary_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let t1 = tmp.join("inferprobe_merge_a.json");
    let t2 = tmp.join("inferprobe_merge_b.ndjson");
    let out = tmp.join("inferprobe_merge_out.json");
    std::fs::write(
        &t1,
        r#"{"spans":[{"name":"post","stage":"out","start_us":200,"duration_us":1500,"device":"cpu","rss_kb":4096}]}"#,
    )
    .unwrap();
    std::fs::write(
        &t2,
        "{\"name\":\"prep\",\"stage\":\"in\",\"start_us\":50,\"duration_us\":500,\"device\":\"gpu:0\",\"rss_kb\":8192}\n",
    )
    .unwrap();

    let out_cmd = Command::new(bin)
        .args([
            "merge-traces",
            t1.to_str().unwrap(),
            t2.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(out_cmd.status.success());
    let summary_json = String::from_utf8_lossy(&out_cmd.stdout);
    assert!(summary_json.contains(
        "\"input_traces\":2,\"total_spans\":2,\"total_duration_ms\":2.000,\"peak_rss_kb\":8192"
    ));
    let merged = std::fs::read_to_string(&out).unwrap();
    assert!(merged.starts_with('[') && merged.ends_with(']'));
    assert!(merged.find("\"name\":\"prep\"").unwrap() < merged.find("\"name\":\"post\"").unwrap());
    assert!(merged.contains("\"device\":\"gpu:0\",\"rss_kb\":8192"));

    let stdout_json = Command::new(bin)
        .args([
            "merge-traces",
            t1.to_str().unwrap(),
            t2.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(stdout_json.status.success());
    assert_eq!(String::from_utf8_lossy(&stdout_json.stdout).trim(), merged);

    let text_cmd = Command::new(bin)
        .args(["merge-traces", t1.to_str().unwrap(), t2.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(text_cmd.status.success());
    assert!(String::from_utf8_lossy(&text_cmd.stdout)
        .contains("inferprobe merge-traces (inputs=2, spans=2"));

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout).contains(
        "inferprobe merge-traces <input1.json> <input2.json> [more...] [--out <path>] [--json]"
    ));
    let _ = [t1, t2, out].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_merge_traces_multi_inputs_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let chrome = tmp.join("inferprobe_merge_chrome.json");
    let spans = tmp.join("inferprobe_merge_spans.json");
    let empty = tmp.join("inferprobe_merge_empty.json");
    let bad = tmp.join("inferprobe_merge_bad.json");
    let out = tmp.join("inferprobe_merge_multi.json");
    std::fs::write(&chrome, r#"{"traceEvents":[{"name":"zeta","cat":"c","ph":"X","ts":100,"dur":2000,"args":{"device":"gpu:1","rss_kb":2048}}]}"#).unwrap();
    std::fs::write(&spans, r#"{"spans":[{"name":"alpha","stage":"in","start_us":100,"duration_us":3000,"rss_kb":4096}]}"#).unwrap();
    std::fs::write(&empty, r#"{"spans":[]}"#).unwrap();
    std::fs::write(&bad, "{bad").unwrap();

    let text_out = Command::new(bin)
        .args([
            "merge-traces",
            chrome.to_str().unwrap(),
            spans.to_str().unwrap(),
            empty.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(text_out.status.success());
    assert!(String::from_utf8_lossy(&text_out.stdout).contains("inputs=3, spans=2"));
    let merged = std::fs::read_to_string(&out).unwrap();
    assert!(merged.find("\"name\":\"alpha\"").unwrap() < merged.find("\"name\":\"zeta\"").unwrap());

    let top_res = Command::new(bin)
        .args(["top", out.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(top_res.status.success());
    assert!(String::from_utf8_lossy(&top_res.stdout).contains("\"total_spans\":2"));

    for bad_args in [
        &["merge-traces", chrome.to_str().unwrap()][..],
        &["merge-traces", chrome.to_str().unwrap(), "missing_26.json"],
        &[
            "merge-traces",
            empty.to_str().unwrap(),
            empty.to_str().unwrap(),
        ],
        &[
            "merge-traces",
            chrome.to_str().unwrap(),
            bad.to_str().unwrap(),
        ],
        &[
            "merge-traces",
            chrome.to_str().unwrap(),
            spans.to_str().unwrap(),
            "--bogus",
        ],
    ] {
        assert_eq!(
            Command::new(bin).args(bad_args).status().unwrap().code(),
            Some(1)
        );
    }
    let _ = [chrome, spans, empty, bad, out]
        .iter()
        .map(std::fs::remove_file)
        .count();
}

#[test]
fn test_cli_filter_trace_out_json_text_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let trace = tmp.join("inferprobe_filter_in.json");
    let out = tmp.join("inferprobe_filter_out.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":10,"duration_us":500,"device":"cpu","rss_kb":2048},{"name":"infer_a","stage":"gpu","start_us":510,"duration_us":2500,"device":"gpu:0","rss_kb":8192},{"name":"infer_b","stage":"npu","start_us":3010,"duration_us":1500,"device":"npu:0","rss_kb":4096}]}"#,
    )
    .unwrap();

    let json_cmd = Command::new(bin)
        .args([
            "filter-trace",
            trace.to_str().unwrap(),
            "--min-ms",
            "1.5",
            "--out",
            out.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(json_cmd.status.success());
    let rep_json = String::from_utf8_lossy(&json_cmd.stdout);
    assert!(rep_json.contains("\"total_spans\":3,\"matched_spans\":2,\"total_duration_ms\":4.000"));
    assert!(rep_json.contains("\"min_duration_ms\":1.500,\"name_contains\":null"));

    let saved = std::fs::read_to_string(&out).unwrap();
    assert!(saved.starts_with('[') && saved.ends_with(']'));
    assert!(
        saved.find("\"name\":\"infer_a\"").unwrap() < saved.find("\"name\":\"infer_b\"").unwrap()
    );
    assert!(saved.contains("\"device\":\"gpu:0\",\"rss_kb\":8192"));

    let top_res = Command::new(bin)
        .args(["top", out.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(
        top_res.status.success()
            && String::from_utf8_lossy(&top_res.stdout).contains("\"total_spans\":2")
    );

    let text_cmd = Command::new(bin)
        .args([
            "filter-trace",
            trace.to_str().unwrap(),
            "--name-contains",
            "infer",
        ])
        .output()
        .unwrap();
    assert!(text_cmd.status.success());
    assert!(
        String::from_utf8_lossy(&text_cmd.stdout).contains("matched=2/3, total_duration_ms=4.000")
    );

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout).contains(
        "inferprobe filter-trace <trace.json> [--min-ms X] [--name-contains S] [--out <path>] [--json]"
    ));
    let _ = [trace, out].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_filter_trace_combined_filters_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let ndjson = tmp.join("inferprobe_filter_ndjson.ndjson");
    let bad = tmp.join("inferprobe_filter_bad.json");
    std::fs::write(
        &ndjson,
        concat!(
            "{\"name\":\"prep\",\"stage\":\"in\",\"start_us\":0,\"duration_us\":3000,\"rss_kb\":1024}\n",
            "{\"name\":\"infer_fast\",\"stage\":\"gpu\",\"start_us\":3000,\"duration_us\":800,\"rss_kb\":2048}\n",
            "{\"name\":\"infer_slow\",\"stage\":\"gpu\",\"start_us\":3800,\"duration_us\":4200,\"rss_kb\":8192}\n",
        ),
    )
    .unwrap();
    std::fs::write(&bad, "{bad").unwrap();

    let combined = Command::new(bin)
        .args([
            "filter-trace",
            ndjson.to_str().unwrap(),
            "--min-ms",
            "2.0",
            "--name-contains",
            "infer",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(combined.status.success());
    let json = String::from_utf8_lossy(&combined.stdout);
    assert!(json.contains("\"total_spans\":3,\"matched_spans\":1,\"total_duration_ms\":4.200"));
    assert!(json.contains("\"name\":\"infer_slow\""));

    let empty_match = Command::new(bin)
        .args([
            "filter-trace",
            ndjson.to_str().unwrap(),
            "--min-ms",
            "99.0",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(empty_match.status.success());
    assert!(String::from_utf8_lossy(&empty_match.stdout)
        .contains("\"matched_spans\":0,\"total_duration_ms\":0.000"));

    for bad_args in [
        &["filter-trace", "missing_28.json", "--min-ms", "1"][..],
        &["filter-trace", bad.to_str().unwrap(), "--min-ms", "1"],
        &["filter-trace", ndjson.to_str().unwrap()],
        &[
            "filter-trace",
            ndjson.to_str().unwrap(),
            "--name-contains",
            "",
        ],
        &["filter-trace", ndjson.to_str().unwrap(), "--min-ms", "-1"],
        &[
            "filter-trace",
            ndjson.to_str().unwrap(),
            "--min-ms",
            "1",
            "--bogus",
        ],
    ] {
        assert_eq!(
            Command::new(bin).args(bad_args).status().unwrap().code(),
            Some(1)
        );
    }
    let _ = [ndjson, bad].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_export_csv_stdout_out_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let trace = tmp.join("inferprobe_export_csv_in.json");
    let out = tmp.join("inferprobe_export_csv_out.csv");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"plain","stage":"in","start_us":0,"duration_us":500,"rss_kb":2048},{"name":"a,b","stage":"gpu","start_us":500,"duration_us":2500,"rss_kb":8192},{"name":"say \"hi\"","stage":"out","start_us":3000,"duration_us":1000,"rss_kb":4096}]}"#,
    )
    .unwrap();
    let expected = "name,start_us,duration_ms,rss_kb\nplain,0,0.500,2048\n\"a,b\",500,2.500,8192\n\"say \"\"hi\"\"\",3000,1.000,4096\n";

    let stdout_cmd = Command::new(bin)
        .args(["export-csv", trace.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(stdout_cmd.status.success());
    assert_eq!(String::from_utf8_lossy(&stdout_cmd.stdout), expected);

    let file_cmd = Command::new(bin)
        .args([
            "export-csv",
            trace.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(file_cmd.status.success());
    assert!(String::from_utf8_lossy(&file_cmd.stdout).contains("Exported 3 spans to"));
    assert_eq!(std::fs::read_to_string(&out).unwrap(), expected);

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout)
        .contains("inferprobe export-csv <trace.json> [--out <path.csv>]"));
    let _ = [trace, out].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_export_csv_ndjson_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let ndjson = tmp.join("inferprobe_export_csv_in.ndjson");
    let empty = tmp.join("inferprobe_export_csv_empty.json");
    let bad = tmp.join("inferprobe_export_csv_bad.json");
    std::fs::write(
        &ndjson,
        "{\"name\":\"prep\",\"stage\":\"in\",\"start_us\":10,\"duration_us\":1500,\"rss_kb\":1024}\n{\"name\":\"line\\n2\",\"stage\":\"gpu\",\"start_us\":1510,\"duration_us\":2500,\"rss_kb\":4096}\n",
    )
    .unwrap();
    std::fs::write(&empty, r#"{"spans":[]}"#).unwrap();
    std::fs::write(&bad, "{bad").unwrap();

    let nd = ndjson.to_str().unwrap();
    let out = Command::new(bin).args(["export-csv", nd]).output().unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "name,start_us,duration_ms,rss_kb\nprep,10,1.500,1024\n\"line\n2\",1510,2.500,4096\n"
    );

    for bad_args in [
        &["export-csv"][..],
        &["export-csv", "missing_30.json"],
        &["export-csv", bad.to_str().unwrap()],
        &["export-csv", empty.to_str().unwrap()],
        &["export-csv", nd, "--bogus"],
        &["export-csv", nd, "--out"],
        &["export-csv", nd, "--out", "a", "--out", "b"],
    ] {
        assert_eq!(
            Command::new(bin).args(bad_args).status().unwrap().code(),
            Some(1)
        );
    }
    let _ = [ndjson, empty, bad]
        .iter()
        .map(std::fs::remove_file)
        .count();
}

#[test]
fn test_cli_check_memory_pass_json_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let trace = tmp.join("inferprobe_mem_pass.json");
    let ndjson = tmp.join("inferprobe_mem_pass.ndjson");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":1000,"rss_kb":0},{"name":"a","stage":"gpu","start_us":100,"duration_us":1000,"rss_kb":8192},{"name":"b","stage":"gpu","start_us":200,"duration_us":1000,"rss_kb":12288}]}"#,
    )
    .unwrap();
    std::fs::write(
        &ndjson,
        "{\"name\":\"s0\",\"stage\":\"gpu\",\"start_us\":0,\"duration_us\":1000,\"rss_kb\":4096}\n{\"name\":\"s1\",\"stage\":\"gpu\",\"start_us\":100,\"duration_us\":1000,\"rss_kb\":6144}\n",
    )
    .unwrap();

    let text_out = Command::new(bin)
        .args([
            "check-memory",
            trace.to_str().unwrap(),
            "--max-rss-mb",
            "16",
            "--max-growth-mb",
            "4",
        ])
        .output()
        .unwrap();
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains("inferprobe check-memory (spans=3, measured=2)"));
    assert!(text.contains("growth=4096KB") && text.contains("STATUS: PASSED (0 violations)"));

    let json_out = Command::new(bin)
        .args([
            "check-memory",
            ndjson.to_str().unwrap(),
            "--max-growth-mb",
            "2",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    let json = String::from_utf8_lossy(&json_out.stdout);
    assert!(json.contains("\"passed\":true,\"total_spans\":2,\"measured_spans\":2"));
    assert!(json.contains(
        "\"initial_rss_kb\":4096,\"peak_rss_kb\":6144,\"final_rss_kb\":6144,\"growth_kb\":2048"
    ));

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout).contains(
        "inferprobe check-memory <trace.json> [--max-rss-mb M] [--max-growth-mb G] [--json]"
    ));
    let _ = [trace, ndjson].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_memory_breaches_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let chrome = tmp.join("inferprobe_mem_chrome.json");
    let zero = tmp.join("inferprobe_mem_zero.json");
    let bad = tmp.join("inferprobe_mem_bad.json");
    std::fs::write(
        &chrome,
        r#"{"traceEvents":[{"name":"init","cat":"c","ph":"X","ts":0,"dur":1000,"args":{"rss_kb":8192}},{"name":"leak","cat":"c","ph":"X","ts":1000,"dur":1000,"args":{"rss_kb":40960}}]}"#,
    )
    .unwrap();
    std::fs::write(
        &zero,
        r#"{"spans":[{"name":"z","stage":"s","start_us":0,"duration_us":100,"rss_kb":0}]}"#,
    )
    .unwrap();
    std::fs::write(&bad, "{bad").unwrap();

    let breach = Command::new(bin)
        .args([
            "check-memory",
            chrome.to_str().unwrap(),
            "--max-rss-mb",
            "32",
            "--max-growth-mb",
            "8",
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(breach.status.code(), Some(1));
    let json = String::from_utf8_lossy(&breach.stdout);
    assert!(
        json.contains("\"passed\":false")
            && json.contains("peak_rss_kb 40960KB > 32768KB")
            && json.contains("growth_kb 32768KB > 8192KB")
    );

    let fail_text = Command::new(bin)
        .args([
            "check-memory",
            chrome.to_str().unwrap(),
            "--max-growth-mb",
            "8",
        ])
        .output()
        .unwrap();
    assert_eq!(fail_text.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&fail_text.stdout).contains("[FAIL] growth_kb 32768KB > 8192KB")
    );

    let ch = chrome.to_str().unwrap();
    for bad_args in [
        &["check-memory", "missing_mem_32.json", "--max-rss-mb", "8"][..],
        &["check-memory", zero.to_str().unwrap(), "--max-rss-mb", "8"],
        &["check-memory", bad.to_str().unwrap(), "--max-rss-mb", "8"],
        &["check-memory", ch],
        &["check-memory", ch, "--max-growth-mb", "-1"],
        &["check-memory", ch, "--max-rss-mb", "NaN"],
        &["check-memory", ch, "--max-rss-mb", "8", "--bogus"],
    ] {
        assert_eq!(
            Command::new(bin).args(bad_args).status().unwrap().code(),
            Some(1)
        );
    }
    let _ = [chrome, zero, bad].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_group_by_text_json_ndjson_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let trace = tmp.join("inferprobe_groupby_trace.json");
    let ndjson = tmp.join("inferprobe_groupby_spans.ndjson");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":1000},{"name":"matmul","stage":"gpu","start_us":1000,"duration_us":2000},{"name":"matmul","stage":"gpu","start_us":3000,"duration_us":4000},{"name":"post","stage":"out","start_us":7000,"duration_us":3000}]}"#,
    )
    .unwrap();
    std::fs::write(
        &ndjson,
        "{\"name\":\"a\",\"stage\":\"s\",\"start_us\":0,\"duration_us\":1000}\n{\"name\":\"b\",\"stage\":\"s\",\"start_us\":1000,\"duration_us\":3000}\n{\"name\":\"a\",\"stage\":\"s\",\"start_us\":4000,\"duration_us\":1000}\n",
    )
    .unwrap();

    let text_out = Command::new(bin)
        .args(["group-by", trace.to_str().unwrap(), "--limit", "2"])
        .output()
        .unwrap();
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains(
        "inferprobe group-by (showing 2/3 span names, spans=4, sort_by=total, total=10.000ms)"
    ));
    assert!(text.contains("#1      6.000ms ( 60.0%) matmul [count=2, avg=3.000ms, max=4.000ms]"));
    assert!(text.contains("#2      3.000ms ( 30.0%) post [count=1, avg=3.000ms, max=3.000ms]"));
    assert!(!text.contains("#3"));

    let json_out = Command::new(bin)
        .args([
            "group-by",
            ndjson.to_str().unwrap(),
            "--sort-by",
            "count",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    let json = String::from_utf8_lossy(&json_out.stdout);
    assert!(json
        .contains("\"total_spans\":3,\"unique_span_names\":2,\"limit\":10,\"sort_by\":\"count\""));
    assert!(json.contains("\"rank\":1,\"name\":\"a\",\"count\":2,\"total_ms\":2.000"));
    assert!(json.contains("\"rank\":2,\"name\":\"b\",\"count\":1,\"total_ms\":3.000"));

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout).contains(
        "inferprobe group-by <trace.json> [--sort-by total|count|avg|max] [--limit N] [--json]"
    ));
    let _ = [trace, ndjson].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_group_by_sort_modes_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let chrome = tmp.join("inferprobe_groupby_chrome.json");
    let empty = tmp.join("inferprobe_groupby_empty.json");
    let bad = tmp.join("inferprobe_groupby_bad.json");
    std::fs::write(
        &chrome,
        r#"{"traceEvents":[{"name":"beta","cat":"c","ph":"X","ts":0,"dur":3000},{"name":"alpha","cat":"c","ph":"X","ts":3000,"dur":1000},{"name":"alpha","cat":"c","ph":"X","ts":4000,"dur":5000}]}"#,
    )
    .unwrap();
    std::fs::write(&empty, r#"{"spans":[]}"#).unwrap();
    std::fs::write(&bad, "{bad").unwrap();

    let ch = chrome.to_str().unwrap();
    let avg_out = Command::new(bin)
        .args(["group-by", ch, "--sort-by", "avg", "--json"])
        .output()
        .unwrap();
    assert!(avg_out.status.success());
    let avg_json = String::from_utf8_lossy(&avg_out.stdout);
    assert!(avg_json.contains("\"sort_by\":\"avg\""));
    assert!(
        avg_json.find("\"rank\":1,\"name\":\"alpha\"").unwrap()
            < avg_json.find("\"rank\":2,\"name\":\"beta\"").unwrap()
    );

    let max_out = Command::new(bin)
        .args(["group-by", ch, "--sort-by", "max", "--json"])
        .output()
        .unwrap();
    assert!(max_out.status.success());
    let max_json = String::from_utf8_lossy(&max_out.stdout);
    assert!(max_json.contains("\"sort_by\":\"max\"") && max_json.contains("\"max_ms\":5.000"));

    for bad_args in [
        &["group-by", "missing_group_34.json"][..],
        &["group-by", empty.to_str().unwrap()],
        &["group-by", bad.to_str().unwrap()],
        &["group-by", ch, "--limit", "0"],
        &["group-by", ch, "--sort-by", "p99"],
        &["group-by", ch, "--bogus"],
    ] {
        assert_eq!(
            Command::new(bin).args(bad_args).status().unwrap().code(),
            Some(1)
        );
    }
    let _ = [chrome, empty, bad]
        .iter()
        .map(std::fs::remove_file)
        .count();
}

#[test]
fn test_cli_tail_latency_text_json_ndjson_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let (trace, ndjson) = (
        tmp.join("inferprobe_tail_trace.json"),
        tmp.join("inferprobe_tail_spans.ndjson"),
    );
    std::fs::write(&trace, r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":1000},{"name":"matmul","stage":"gpu","start_us":1000,"duration_us":1000},{"name":"matmul","stage":"gpu","start_us":2000,"duration_us":3000},{"name":"matmul","stage":"gpu","start_us":5000,"duration_us":5000},{"name":"post","stage":"out","start_us":10000,"duration_us":2500}]}"#).unwrap();
    std::fs::write(&ndjson, "{\"name\":\"a\",\"stage\":\"s\",\"start_us\":0,\"duration_us\":1000}\n{\"name\":\"b\",\"stage\":\"s\",\"start_us\":1000,\"duration_us\":4000}\n{\"name\":\"a\",\"stage\":\"s\",\"start_us\":5000,\"duration_us\":3000}\n").unwrap();

    let text_out = Command::new(bin)
        .args(["tail-latency", trace.to_str().unwrap(), "--limit", "2"])
        .output()
        .unwrap();
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains("inferprobe tail-latency (showing 2/3 span names, spans=5)"));
    assert!(text
        .contains("#1  p99=    4.960ms matmul [count=3, p50=3.000ms, p95=4.800ms, max=5.000ms]"));
    assert!(
        text.contains("#2  p99=    2.500ms post [count=1, p50=2.500ms, p95=2.500ms, max=2.500ms]")
            && !text.contains("#3")
    );

    let json_out = Command::new(bin)
        .args(["tail-latency", ndjson.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    let json = String::from_utf8_lossy(&json_out.stdout);
    assert!(json.contains("\"total_spans\":3,\"unique_span_names\":2,\"limit\":10"));
    assert!(json.contains("\"rank\":1,\"name\":\"b\",\"count\":1,\"p50_ms\":4.000,\"p95_ms\":4.000,\"p99_ms\":4.000,\"max_ms\":4.000"));
    assert!(json.contains("\"rank\":2,\"name\":\"a\",\"count\":2,\"p50_ms\":2.000,\"p95_ms\":2.900,\"p99_ms\":2.980,\"max_ms\":3.000"));

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout)
        .contains("inferprobe tail-latency <trace.json> [--limit N] [--json]"));
    let _ = [trace, ndjson].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_tail_latency_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let chrome = tmp.join("inferprobe_tail_chrome.json");
    let empty = tmp.join("inferprobe_tail_empty.json");
    let bad = tmp.join("inferprobe_tail_bad.json");
    std::fs::write(&chrome, r#"{"traceEvents":[{"name":"beta","cat":"c","ph":"X","ts":0,"dur":3000},{"name":"alpha","cat":"c","ph":"X","ts":3000,"dur":1000},{"name":"alpha","cat":"c","ph":"X","ts":4000,"dur":5000}]}"#).unwrap();
    std::fs::write(&empty, r#"{"spans":[]}"#).unwrap();
    std::fs::write(&bad, "{bad").unwrap();

    let ch = chrome.to_str().unwrap();
    let out = Command::new(bin)
        .args(["tail-latency", ch, "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let json = String::from_utf8_lossy(&out.stdout);
    assert!(
        json.find("\"rank\":1,\"name\":\"alpha\"").unwrap()
            < json.find("\"rank\":2,\"name\":\"beta\"").unwrap()
    );

    for bad_args in [
        &["tail-latency"][..],
        &["tail-latency", "missing_tail_36.json"],
        &["tail-latency", empty.to_str().unwrap()],
        &["tail-latency", bad.to_str().unwrap()],
        &["tail-latency", ch, "--limit", "0"],
        &["tail-latency", ch, "--limit", "2", "--limit", "3"],
        &["tail-latency", ch, "--bogus"],
    ] {
        assert_eq!(
            Command::new(bin).args(bad_args).status().unwrap().code(),
            Some(1)
        );
    }
    let _ = [chrome, empty, bad]
        .iter()
        .map(std::fs::remove_file)
        .count();
}

#[test]
fn test_cli_summary_text_json_ndjson_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let (trace, ndjson) = (
        tmp.join("inferprobe_summary_trace.json"),
        tmp.join("inferprobe_summary_spans.ndjson"),
    );
    std::fs::write(&trace, r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":1000,"rss_kb":2048},{"name":"matmul","stage":"gpu","start_us":1000,"duration_us":2000,"rss_kb":8192},{"name":"matmul","stage":"gpu","start_us":3000,"duration_us":4000,"rss_kb":4096},{"name":"post","stage":"out","start_us":7000,"duration_us":3000,"rss_kb":4096}]}"#).unwrap();
    std::fs::write(&ndjson, "{\"name\":\"a\",\"stage\":\"s\",\"start_us\":0,\"duration_us\":1000}\n{\"name\":\"b\",\"stage\":\"s\",\"start_us\":1000,\"duration_us\":3000}\n").unwrap();

    let text_out = Command::new(bin)
        .args(["summary", trace.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains("inferprobe summary (spans=4, unique_names=3, total=10.000ms)"));
    assert!(text.contains("latency: p50=2.500ms, p95=3.850ms, p99=3.970ms"));
    assert!(text.contains("peak_rss: 8192KB") && text.contains("slowest: matmul (4.000ms)"));

    let json_out = Command::new(bin)
        .args(["summary", ndjson.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    let json = String::from_utf8_lossy(&json_out.stdout);
    assert!(json.contains("\"span_count\":2,\"unique_names\":2,\"total_duration_ms\":4.000"));
    assert!(json.contains("\"p50_ms\":2.000,\"p95_ms\":2.900,\"p99_ms\":2.980,\"peak_rss_kb\":null,\"slowest_span_name\":\"b\",\"slowest_duration_ms\":3.000"));

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(
        String::from_utf8_lossy(&help.stdout).contains("inferprobe summary <trace.json> [--json]")
    );
    let _ = [trace, ndjson].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_summary_chrome_tie_break_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let chrome = tmp.join("inferprobe_summary_chrome.json");
    let empty = tmp.join("inferprobe_summary_empty.json");
    let bad = tmp.join("inferprobe_summary_bad.json");
    std::fs::write(&chrome, r#"{"traceEvents":[{"name":"beta","cat":"c","ph":"X","ts":0,"dur":5000,"args":{"rss_kb":4096}},{"name":"alpha","cat":"c","ph":"X","ts":5000,"dur":5000,"args":{"rss_kb":16384}}]}"#).unwrap();
    std::fs::write(&empty, r#"{"spans":[]}"#).unwrap();
    std::fs::write(&bad, "{bad").unwrap();

    let ch = chrome.to_str().unwrap();
    let out = Command::new(bin)
        .args(["summary", ch, "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let json = String::from_utf8_lossy(&out.stdout);
    assert!(json.contains("\"span_count\":2,\"unique_names\":2,\"total_duration_ms\":10.000"));
    assert!(json.contains(
        "\"peak_rss_kb\":16384,\"slowest_span_name\":\"alpha\",\"slowest_duration_ms\":5.000"
    ));

    for bad_args in [
        &["summary"][..],
        &["summary", "--json"],
        &["summary", "missing_summary_38.json"],
        &["summary", empty.to_str().unwrap()],
        &["summary", bad.to_str().unwrap()],
        &["summary", ch, "--json", "--json"],
        &["summary", ch, "--bogus"],
        &["summary", ch, "extra.json"],
    ] {
        assert_eq!(
            Command::new(bin).args(bad_args).status().unwrap().code(),
            Some(1)
        );
    }
    let _ = [chrome, empty, bad]
        .iter()
        .map(std::fs::remove_file)
        .count();
}

#[test]
fn test_cli_validate_text_json_ndjson_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let (trace, ndjson) = (
        tmp.join("inferprobe_validate_ok.json"),
        tmp.join("inferprobe_validate_ok.ndjson"),
    );
    std::fs::write(&trace, r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":1000},{"name":"infer","stage":"gpu","start_us":1000,"duration_us":2000},{"name":"infer","stage":"gpu","start_us":3000,"duration_us":1500}]}"#).unwrap();
    std::fs::write(&ndjson, "{\"name\":\"a\",\"stage\":\"s\",\"start_us\":0,\"duration_us\":100}\n{\"name\":\"b\",\"stage\":\"s\",\"start_us\":100,\"duration_us\":200}\n").unwrap();

    let text_out = Command::new(bin)
        .args(["validate", trace.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains("inferprobe validate (spans=3, unique_names=2)"));
    assert!(text.contains("STATUS: VALID"));

    let json_out = Command::new(bin)
        .args(["validate", ndjson.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    let json = String::from_utf8_lossy(&json_out.stdout);
    assert_eq!(
        json.trim(),
        "{\"valid\":true,\"span_count\":2,\"unique_names\":2,\"error\":null}"
    );

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(
        String::from_utf8_lossy(&help.stdout).contains("inferprobe validate <trace.json> [--json]")
    );
    let _ = [trace, ndjson].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_validate_chrome_invalid_traces_and_bad_flags() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let files =
        ["chrome", "empty", "blank", "bad"].map(|n| tmp.join(format!("inferprobe_val_{n}.json")));
    let payloads = [
        r#"{"traceEvents":[{"name":"alpha","cat":"c","ph":"X","ts":0,"dur":1000},{"name":"beta","cat":"c","ph":"X","ts":1000,"dur":2000}]}"#,
        r#"{"spans":[]}"#,
        r#"{"spans":[{"name":" ","stage":"s","start_us":0,"duration_us":10}]}"#,
        "{bad",
    ];
    for (p, s) in files.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let ch = files[0].to_str().unwrap();
    let check = |a: &[&str], code: i32, needle: &str| {
        let out = Command::new(bin).args(a).output().unwrap();
        assert_eq!(out.status.code(), Some(code));
        assert!(String::from_utf8_lossy(&out.stdout).contains(needle));
    };
    check(
        &["validate", ch, "--json"],
        0,
        "\"valid\":true,\"span_count\":2,\"unique_names\":2",
    );
    check(
        &["validate", files[1].to_str().unwrap(), "--json"],
        1,
        "\"valid\":false,\"span_count\":0,\"unique_names\":0",
    );
    check(
        &["validate", files[2].to_str().unwrap()],
        1,
        "STATUS: INVALID",
    );
    for bad_args in [
        &["validate"][..],
        &["validate", "--json"],
        &["validate", "missing_validate_40.json"],
        &["validate", files[3].to_str().unwrap()],
        &["validate", ch, "--json", "--json"],
        &["validate", ch, "--bogus"],
        &["validate", ch, "extra.json"],
    ] {
        check(bad_args, 1, "");
    }
    let _ = files.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_timeline_text_json_ndjson_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let (trace, ndjson) = (
        tmp.join("inferprobe_timeline_trace.json"),
        tmp.join("inferprobe_timeline_spans.ndjson"),
    );
    std::fs::write(&trace, r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":4000},{"name":"b","stage":"s","start_us":1000,"duration_us":3000},{"name":"c","stage":"s","start_us":2000,"duration_us":3000}]}"#).unwrap();
    std::fs::write(&ndjson, "{\"name\":\"x\",\"stage\":\"s\",\"start_us\":0,\"duration_us\":1000}\n{\"name\":\"y\",\"stage\":\"s\",\"start_us\":1000,\"duration_us\":3000}\n").unwrap();

    let text_out = Command::new(bin)
        .args(["timeline", trace.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains("inferprobe timeline (spans=3, window=0..5000us)"));
    assert!(text.contains("wall_clock: 5.000ms | total_span: 10.000ms | concurrency: 2.000x"));

    let json_out = Command::new(bin)
        .args(["timeline", ndjson.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&json_out.stdout).trim(),
        "{\"span_count\":2,\"min_start_us\":0,\"max_end_us\":4000,\"wall_clock_ms\":4.000,\"total_span_ms\":4.000,\"concurrency_factor\":1.000}"
    );

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(
        String::from_utf8_lossy(&help.stdout).contains("inferprobe timeline <trace.json> [--json]")
    );
    let _ = [trace, ndjson].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_timeline_chrome_zero_wall_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let files =
        ["chrome", "zero", "empty", "bad"].map(|n| tmp.join(format!("inferprobe_tl_{n}.json")));
    let payloads = [
        r#"{"traceEvents":[{"name":"a","cat":"c","ph":"X","ts":1000,"dur":2000},{"name":"b","cat":"c","ph":"X","ts":5000,"dur":1000}]}"#,
        r#"{"spans":[{"name":"z","stage":"s","start_us":100,"duration_us":0}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in files.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let ch = files[0].to_str().unwrap();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run(&["timeline", ch, "--json"]).stdout).trim(),
        "{\"span_count\":2,\"min_start_us\":1000,\"max_end_us\":6000,\"wall_clock_ms\":5.000,\"total_span_ms\":3.000,\"concurrency_factor\":0.600}"
    );
    let z = run(&["timeline", files[1].to_str().unwrap(), "--json"]);
    assert!(
        z.status.success()
            && String::from_utf8_lossy(&z.stdout).contains("\"concurrency_factor\":0.000")
    );
    for bad in [
        &["timeline"][..],
        &["timeline", "--json"],
        &["timeline", "missing_timeline_42.json"],
        &["timeline", files[2].to_str().unwrap()],
        &["timeline", files[3].to_str().unwrap()],
        &["timeline", ch, "--json", "--json"],
        &["timeline", ch, "--bogus"],
        &["timeline", ch, "extra.json"],
    ] {
        assert_eq!(run(bad).status.code(), Some(1));
    }
    let _ = files.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_flame_fold_stdout_out_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let trace = tmp.join("inferprobe_flame_fold_in.json");
    let out = tmp.join("inferprobe_flame_fold_out.folded");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"forward pass","stage":"gpu","start_us":0,"duration_us":1500},{"name":"prep","stage":"in","start_us":1500,"duration_us":500},{"name":"forward\npass","stage":"gpu","start_us":2000,"duration_us":2500}]}"#,
    )
    .unwrap();
    let expected = "forward_pass 4000\nprep 500\n";

    let stdout_cmd = Command::new(bin)
        .args(["flame-fold", trace.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(stdout_cmd.status.success());
    assert_eq!(String::from_utf8_lossy(&stdout_cmd.stdout), expected);

    let file_cmd = Command::new(bin)
        .args([
            "flame-fold",
            trace.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(file_cmd.status.success());
    assert!(String::from_utf8_lossy(&file_cmd.stdout).contains("Exported 3 spans to"));
    assert_eq!(std::fs::read_to_string(&out).unwrap(), expected);

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout)
        .contains("inferprobe flame-fold <trace.json> [--out <path.folded>]"));
    let _ = [trace, out].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_flame_fold_ndjson_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let files = ["in.ndjson", "chrome.json", "empty.json", "bad.json"]
        .map(|n| tmp.join(format!("inferprobe_ff_{n}")));
    let payloads = [
        "{\"name\":\"z stage\",\"stage\":\"s\",\"start_us\":0,\"duration_us\":100}\n{\"name\":\"a\\tb\",\"stage\":\"s\",\"start_us\":100,\"duration_us\":200}\n{\"name\":\"a_b\",\"stage\":\"s\",\"start_us\":300,\"duration_us\":50}\n",
        r#"{"traceEvents":[{"name":"beta","cat":"c","ph":"X","ts":0,"dur":300},{"name":"alpha","cat":"c","ph":"X","ts":300,"dur":150}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in files.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let nd = files[0].to_str().unwrap();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run(&["flame-fold", nd]).stdout),
        "a_b 250\nz_stage 100\n"
    );
    assert_eq!(
        String::from_utf8_lossy(&run(&["flame-fold", files[1].to_str().unwrap()]).stdout),
        "alpha 150\nbeta 300\n"
    );
    for bad_args in [
        &["flame-fold"][..],
        &["flame-fold", "missing_flame_fold_44.json"],
        &["flame-fold", files[2].to_str().unwrap()],
        &["flame-fold", files[3].to_str().unwrap()],
        &["flame-fold", nd, "--bogus"],
        &["flame-fold", nd, "--out"],
        &["flame-fold", nd, "--out", "a", "--out", "b"],
        &["flame-fold", nd, "extra.json"],
    ] {
        assert_eq!(run(bad_args).status.code(), Some(1));
    }
    let _ = files.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_diff_pass_json_ndjson_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["b.json", "c.json", "b.ndjson", "c.ndjson"]
        .map(|n| tmp.join(format!("inferprobe_cd_ok_{n}")));
    let payloads = [
        r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":1000},{"name":"infer","stage":"gpu","start_us":1000,"duration_us":2000}]}"#,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":1100},{"name":"infer","stage":"gpu","start_us":1100,"duration_us":1900}]}"#,
        "{\"name\":\"op\",\"stage\":\"s\",\"start_us\":0,\"duration_us\":2000}\n",
        "{\"name\":\"op\",\"stage\":\"s\",\"start_us\":0,\"duration_us\":2100}\n",
    ];
    for (p, s) in f.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let text_out = Command::new(bin)
        .args(["check-diff", f[0].to_str().unwrap(), f[1].to_str().unwrap()])
        .output()
        .unwrap();
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains("inferprobe check-diff (compared=2 names, baseline=2 spans, candidate=2 spans, max_regression_pct=10.00%, regressions=0)"));
    assert!(text.contains("STATUS: PASSED (0/2 span names regressed)"));

    let json_out = Command::new(bin)
        .args([
            "check-diff",
            f[2].to_str().unwrap(),
            f[3].to_str().unwrap(),
            "--max-regression-pct",
            "5",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    assert!(String::from_utf8_lossy(&json_out.stdout)
        .contains("\"passed\":true,\"max_regression_pct\":5.00,\"baseline_spans\":1,\"candidate_spans\":1,\"compared_names\":1,\"regression_count\":0"));

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout).contains(
        "inferprobe check-diff <baseline.json> <candidate.json> [--max-regression-pct P] [--json]"
    ));
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_diff_regressions_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["base.json", "cand.json", "empty.json", "bad.json"]
        .map(|n| tmp.join(format!("inferprobe_cd_err_{n}")));
    let payloads = [
        r#"{"traceEvents":[{"name":"prep","cat":"c","ph":"X","ts":0,"dur":2000},{"name":"infer","cat":"c","ph":"X","ts":2000,"dur":2000}]}"#,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":2500},{"name":"infer","stage":"gpu","start_us":2500,"duration_us":4000}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in f.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let (b, c) = (f[0].to_str().unwrap(), f[1].to_str().unwrap());
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();
    let fail_json = run(&["check-diff", b, c, "--json"]);
    assert_eq!(fail_json.status.code(), Some(1));
    let j = String::from_utf8_lossy(&fail_json.stdout);
    assert!(j.contains("\"passed\":false") && j.contains("\"regression_count\":2"));
    assert!(j.find("\"name\":\"infer\"").unwrap() < j.find("\"name\":\"prep\"").unwrap());

    let fail_text = run(&["check-diff", b, c, "--max-regression-pct", "30"]);
    assert_eq!(fail_text.status.code(), Some(1));
    let t = String::from_utf8_lossy(&fail_text.stdout);
    assert!(
        t.contains("[FAIL] infer +100.00%")
            && t.contains("STATUS: FAILED (1/2 span names regressed)")
    );

    for bad in [
        &["check-diff"][..],
        &["check-diff", b],
        &["check-diff", "missing_cd_46.json", c],
        &["check-diff", b, f[2].to_str().unwrap()],
        &["check-diff", f[3].to_str().unwrap(), c],
        &["check-diff", b, c, "--max-regression-pct", "-1"],
        &["check-diff", b, c, "--max-regression-pct", "NaN"],
        &["check-diff", b, c, "--bogus"],
    ] {
        assert_eq!(run(bad).status.code(), Some(1));
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_slice_trace_out_json_text_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let trace = tmp.join("inferprobe_slice_in_48.json");
    let out = tmp.join("inferprobe_slice_out_48.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":10,"duration_us":490,"device":"cpu","rss_kb":2048},{"name":"infer_a","stage":"gpu","start_us":500,"duration_us":1500,"device":"gpu:0","rss_kb":8192},{"name":"infer_b","stage":"npu","start_us":2000,"duration_us":2500,"device":"npu:0","rss_kb":4096},{"name":"post","stage":"out","start_us":4500,"duration_us":500,"device":"cpu","rss_kb":1024}]}"#,
    )
    .unwrap();

    let json_cmd = Command::new(bin)
        .args([
            "slice-trace",
            trace.to_str().unwrap(),
            "--start-us",
            "500",
            "--end-us",
            "2000",
            "--out",
            out.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(json_cmd.status.success());
    let j = String::from_utf8_lossy(&json_cmd.stdout);
    assert!(j.contains("\"total_spans\":4,\"matched_spans\":2,\"total_duration_ms\":4.000,\"start_us\":500,\"end_us\":2000"));

    let saved = std::fs::read_to_string(&out).unwrap();
    assert!(saved.starts_with('[') && saved.ends_with(']'));
    assert!(
        saved.find("\"name\":\"infer_a\"").unwrap() < saved.find("\"name\":\"infer_b\"").unwrap()
    );
    assert!(saved.contains("\"device\":\"gpu:0\",\"rss_kb\":8192"));

    let top_res = Command::new(bin)
        .args(["top", out.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(
        top_res.status.success()
            && String::from_utf8_lossy(&top_res.stdout).contains("\"total_spans\":2")
    );

    let text_cmd = Command::new(bin)
        .args([
            "slice-trace",
            trace.to_str().unwrap(),
            "--start-us",
            "500",
            "--end-us",
            "2000",
        ])
        .output()
        .unwrap();
    assert!(text_cmd.status.success());
    assert!(String::from_utf8_lossy(&text_cmd.stdout)
        .contains("matched=2/4, window=500us..2000us, total_duration_ms=4.000"));

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout).contains(
        "inferprobe slice-trace <trace.json> [--start-us S] [--end-us E] [--out <path>] [--json]"
    ));
    let _ = [trace, out].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_slice_trace_one_sided_ndjson_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = [
        "in.ndjson",
        "chrome.json",
        "empty.json",
        "bad.json",
        "out.json",
    ]
    .map(|n| tmp.join(format!("inferprobe_st_err_{n}")));
    let payloads = [
        "{\"name\":\"prep\",\"stage\":\"in\",\"start_us\":0,\"duration_us\":500}\n{\"name\":\"infer\",\"stage\":\"gpu\",\"start_us\":1200,\"duration_us\":2500}\n",
        r#"{"traceEvents":[{"name":"alpha","cat":"c","ph":"X","ts":100,"dur":300},{"name":"beta","cat":"c","ph":"X","ts":800,"dur":400}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in f.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let (nd, ch, out) = (
        f[0].to_str().unwrap(),
        f[1].to_str().unwrap(),
        f[4].to_str().unwrap(),
    );
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let from_start = run(&["slice-trace", nd, "--start-us", "1000", "--out", out]);
    assert!(from_start.status.success());
    let from_text = String::from_utf8_lossy(&from_start.stdout);
    assert!(
        from_text.contains("matched=1/2, window=1000us..max")
            && from_text.contains("Sliced trace saved to")
    );

    let to_end = run(&["slice-trace", ch, "--end-us", "100", "--json"]);
    assert!(to_end.status.success());
    assert!(String::from_utf8_lossy(&to_end.stdout).contains(
        "\"matched_spans\":1,\"total_duration_ms\":0.300,\"start_us\":null,\"end_us\":100"
    ));

    let zero_match = run(&["slice-trace", nd, "--start-us", "9000", "--json"]);
    assert!(zero_match.status.success());
    assert!(String::from_utf8_lossy(&zero_match.stdout)
        .contains("\"matched_spans\":0,\"total_duration_ms\":0.000"));

    for bad in [
        &["slice-trace"][..],
        &["slice-trace", "missing_slice_48.json", "--start-us", "0"],
        &["slice-trace", f[2].to_str().unwrap(), "--start-us", "0"],
        &["slice-trace", f[3].to_str().unwrap(), "--end-us", "100"],
        &["slice-trace", nd],
        &["slice-trace", nd, "--start-us", "500", "--end-us", "100"],
        &["slice-trace", nd, "--start-us", "-1"],
        &["slice-trace", nd, "--start-us", "1", "--bogus"],
    ] {
        assert_eq!(run(bad).status.code(), Some(1));
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_rename_spans_out_json_text_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let trace = tmp.join("inferprobe_rename_in_50.json");
    let out = tmp.join("inferprobe_rename_out_50.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"v1_prep","stage":"in","start_us":10,"duration_us":500,"device":"cpu","rss_kb":2048},{"name":"v1_infer","stage":"gpu","start_us":510,"duration_us":2500,"device":"gpu:0","rss_kb":8192},{"name":"post_v1","stage":"out","start_us":3010,"duration_us":1000,"device":"npu:0","rss_kb":4096}]}"#,
    )
    .unwrap();

    let json_cmd = Command::new(bin)
        .args([
            "rename-spans",
            trace.to_str().unwrap(),
            "--from",
            "v1_",
            "--to",
            "v2_",
            "--out",
            out.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(json_cmd.status.success());
    let j = String::from_utf8_lossy(&json_cmd.stdout);
    assert!(j.contains(
        "\"total_spans\":3,\"renamed_count\":2,\"unchanged_count\":1,\"from_prefix\":\"v1_\",\"to_prefix\":\"v2_\""
    ));

    let saved = std::fs::read_to_string(&out).unwrap();
    assert!(saved.starts_with('[') && saved.ends_with(']'));
    assert!(
        saved.find("\"name\":\"v2_prep\"").unwrap() < saved.find("\"name\":\"v2_infer\"").unwrap()
    );
    assert!(
        saved.contains("\"name\":\"post_v1\"")
            && saved.contains("\"device\":\"gpu:0\",\"rss_kb\":8192")
    );

    let diff_res = Command::new(bin)
        .args([
            "diff-traces",
            out.to_str().unwrap(),
            out.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(diff_res.status.success());

    let text_cmd = Command::new(bin)
        .args([
            "rename-spans",
            trace.to_str().unwrap(),
            "--from",
            "v1_",
            "--to",
            "v2_",
        ])
        .output()
        .unwrap();
    assert!(text_cmd.status.success());
    assert!(String::from_utf8_lossy(&text_cmd.stdout)
        .contains("renamed=2/3, unchanged=1, from=\"v1_\", to=\"v2_\""));

    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout).contains(
        "inferprobe rename-spans <trace.json> --from <prefix> --to <new> [--out <path>] [--json]"
    ));
    let _ = [trace, out].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_rename_spans_strip_ndjson_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = [
        "in.ndjson",
        "chrome.json",
        "empty.json",
        "bad.json",
        "exact.json",
        "out.json",
    ]
    .map(|n| tmp.join(format!("inferprobe_rs_err_{n}")));
    let payloads = [
        "{\"name\":\"v1_prep\",\"stage\":\"in\",\"start_us\":0,\"duration_us\":500}\n{\"name\":\"infer\",\"stage\":\"gpu\",\"start_us\":500,\"duration_us\":2500}\n",
        r#"{"traceEvents":[{"name":"alpha","cat":"c","ph":"X","ts":100,"dur":300},{"name":"beta","cat":"c","ph":"X","ts":800,"dur":400}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
        r#"{"spans":[{"name":"v1_","stage":"in","start_us":0,"duration_us":100}]}"#,
    ];
    for (p, s) in f.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let (nd, ch, exact, out) = (
        f[0].to_str().unwrap(),
        f[1].to_str().unwrap(),
        f[4].to_str().unwrap(),
        f[5].to_str().unwrap(),
    );
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let stripped = run(&[
        "rename-spans",
        nd,
        "--from",
        "v1_",
        "--to",
        "",
        "--out",
        out,
    ]);
    assert!(stripped.status.success());
    let text = String::from_utf8_lossy(&stripped.stdout);
    assert!(text.contains("renamed=1/2, unchanged=1") && text.contains("Renamed trace saved to"));
    assert!(std::fs::read_to_string(out)
        .unwrap()
        .contains("\"name\":\"prep\""));

    let zero = run(&[
        "rename-spans",
        ch,
        "--from",
        "miss_",
        "--to",
        "v2_",
        "--json",
    ]);
    assert!(zero.status.success());
    assert!(
        String::from_utf8_lossy(&zero.stdout).contains("\"renamed_count\":0,\"unchanged_count\":2")
    );

    for bad in [
        &["rename-spans"][..],
        &[
            "rename-spans",
            "missing_rename_50.json",
            "--from",
            "v1_",
            "--to",
            "v2_",
        ],
        &[
            "rename-spans",
            f[2].to_str().unwrap(),
            "--from",
            "v1_",
            "--to",
            "v2_",
        ],
        &[
            "rename-spans",
            f[3].to_str().unwrap(),
            "--from",
            "v1_",
            "--to",
            "v2_",
        ],
        &["rename-spans", exact, "--from", "v1_", "--to", ""],
        &["rename-spans", nd, "--from", "v1_"],
        &["rename-spans", nd, "--from", "", "--to", "v2_"],
        &["rename-spans", nd, "--from", "v1_", "--to", "   "],
        &[
            "rename-spans",
            nd,
            "--from",
            "v1_",
            "--to",
            "v2_",
            "--bogus",
        ],
    ] {
        assert_eq!(run(bad).status.code(), Some(1));
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_concurrency_peak_pass_breach_json_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_cp_trace.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":4000},{"name":"b","stage":"s","start_us":1000,"duration_us":3000},{"name":"c","stage":"s","start_us":2000,"duration_us":3000}]}"#,
    )
    .unwrap();
    let p = trace.to_str().unwrap();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let no_limit = run(&["concurrency-peak", p, "--json"]);
    assert!(no_limit.status.success());
    assert!(String::from_utf8_lossy(&no_limit.stdout)
        .contains("\"passed\":true,\"total_spans\":3,\"peak_concurrent\":3,\"peak_at_us\":2000,\"max_concurrent\":null"));

    let pass_text = run(&["concurrency-peak", p, "--max-concurrent", "3"]);
    assert!(pass_text.status.success());
    assert!(String::from_utf8_lossy(&pass_text.stdout)
        .contains("STATUS: PASSED (peak_concurrent=3 <= max_concurrent=3)"));

    let fail_json = run(&["concurrency-peak", p, "--max-concurrent", "2", "--json"]);
    assert_eq!(fail_json.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&fail_json.stdout)
        .contains("\"passed\":false,\"total_spans\":3,\"peak_concurrent\":3,\"peak_at_us\":2000,\"max_concurrent\":2"));

    let fail_text = run(&["concurrency-peak", p, "--max-concurrent", "2"]);
    assert_eq!(fail_text.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&fail_text.stdout)
        .contains("STATUS: FAILED (peak_concurrent=3 > max_concurrent=2)"));

    let help = run(&["--help"]);
    assert!(String::from_utf8_lossy(&help.stdout)
        .contains("inferprobe concurrency-peak <trace.json> [--max-concurrent N] [--json]"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_concurrency_peak_ndjson_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["in.ndjson", "chrome.json", "empty.json", "bad.json"]
        .map(|n| tmp.join(format!("inferprobe_cp_err_{n}")));
    let payloads = [
        "{\"name\":\"prep\",\"stage\":\"in\",\"start_us\":100,\"duration_us\":400}\n{\"name\":\"infer\",\"stage\":\"gpu\",\"start_us\":500,\"duration_us\":500}\n",
        r#"{"traceEvents":[{"name":"a","cat":"c","ph":"X","ts":200,"dur":300},{"name":"b","cat":"c","ph":"X","ts":250,"dur":150}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in f.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let (nd, ch, empty, bad_json) = (
        f[0].to_str().unwrap(),
        f[1].to_str().unwrap(),
        f[2].to_str().unwrap(),
        f[3].to_str().unwrap(),
    );
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let nd_out = run(&["concurrency-peak", nd, "--max-concurrent", "1", "--json"]);
    assert!(nd_out.status.success());
    assert!(String::from_utf8_lossy(&nd_out.stdout)
        .contains("\"passed\":true,\"total_spans\":2,\"peak_concurrent\":1,\"peak_at_us\":100"));

    let ch_out = run(&["concurrency-peak", ch, "--json"]);
    assert!(ch_out.status.success());
    assert!(String::from_utf8_lossy(&ch_out.stdout)
        .contains("\"passed\":true,\"total_spans\":2,\"peak_concurrent\":2,\"peak_at_us\":250"));

    for bad in [
        &["concurrency-peak"][..],
        &["concurrency-peak", "missing_cp_52.json"],
        &["concurrency-peak", empty],
        &["concurrency-peak", bad_json],
        &["concurrency-peak", nd, "--max-concurrent", "0"],
        &["concurrency-peak", nd, "--max-concurrent", "abc"],
        &["concurrency-peak", nd, "--bogus"],
    ] {
        assert_eq!(
            run(bad).status.code(),
            Some(1),
            "expected exit 1 for {bad:?}"
        );
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_gaps_text_json_threshold_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_gaps_trace.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":1000},{"name":"b","stage":"s","start_us":500,"duration_us":1500},{"name":"c","stage":"s","start_us":4000,"duration_us":1000},{"name":"d","stage":"s","start_us":8000,"duration_us":1000},{"name":"e","stage":"s","start_us":10000,"duration_us":500}]}"#,
    )
    .unwrap();
    let p = trace.to_str().unwrap();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let text_out = run(&["gaps", p]);
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains(
        "inferprobe gaps (showing 3/3 gaps, spans=5, min_gap_ms=0.000ms, total_idle=6.000ms)"
    ));
    assert!(text.contains("#1      3.000ms [5000..8000us]"));
    assert!(text.contains("#2      2.000ms [2000..4000us]"));
    assert!(text.contains("#3      1.000ms [9000..10000us]"));

    let json_out = run(&["gaps", p, "--min-gap-ms", "1.5", "--limit", "1", "--json"]);
    assert!(json_out.status.success());
    let json = String::from_utf8_lossy(&json_out.stdout);
    assert!(json.contains(
        "\"total_spans\":5,\"min_gap_ms\":1.500,\"limit\":1,\"gap_count\":2,\"total_idle_ms\":5.000"
    ));
    assert!(
        json.contains("\"gaps\":[{\"rank\":1,\"start_us\":5000,\"end_us\":8000,\"gap_ms\":3.000}]")
    );

    let help = run(&["--help"]);
    assert!(String::from_utf8_lossy(&help.stdout)
        .contains("inferprobe gaps <trace.json> [--min-gap-ms X] [--limit N] [--json]"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_gaps_ndjson_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["in.ndjson", "chrome.json", "empty.json", "bad.json"]
        .map(|n| tmp.join(format!("inferprobe_gaps_err_{n}")));
    let payloads = [
        "{\"name\":\"prep\",\"stage\":\"in\",\"start_us\":100,\"duration_us\":400}\n{\"name\":\"infer\",\"stage\":\"gpu\",\"start_us\":1500,\"duration_us\":500}\n",
        r#"{"traceEvents":[{"name":"a","cat":"c","ph":"X","ts":200,"dur":300},{"name":"b","cat":"c","ph":"X","ts":300,"dur":400}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in f.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let (nd, ch, empty, bad_json) = (
        f[0].to_str().unwrap(),
        f[1].to_str().unwrap(),
        f[2].to_str().unwrap(),
        f[3].to_str().unwrap(),
    );
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let nd_out = run(&["gaps", nd, "--json"]);
    assert!(nd_out.status.success());
    assert!(String::from_utf8_lossy(&nd_out.stdout)
        .contains("\"gap_count\":1,\"total_idle_ms\":1.000,\"gaps\":[{\"rank\":1,\"start_us\":500,\"end_us\":1500,\"gap_ms\":1.000}]"));

    let ch_out = run(&["gaps", ch, "--json"]);
    assert!(ch_out.status.success());
    assert!(String::from_utf8_lossy(&ch_out.stdout)
        .contains("\"total_spans\":2,\"min_gap_ms\":0.000,\"limit\":10,\"gap_count\":0,\"total_idle_ms\":0.000,\"gaps\":[]"));

    for bad in [
        &["gaps"][..],
        &["gaps", "missing_gaps_54.json"],
        &["gaps", empty],
        &["gaps", bad_json],
        &["gaps", nd, "--min-gap-ms", "-1"],
        &["gaps", nd, "--min-gap-ms", "NaN"],
        &["gaps", nd, "--limit", "0"],
        &["gaps", nd, "--bogus"],
    ] {
        assert_eq!(
            run(bad).status.code(),
            Some(1),
            "expected exit 1 for {bad:?}"
        );
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_throughput_pass_breach_json_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_throughput_trace.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":4000},{"name":"b","stage":"s","start_us":2000,"duration_us":3000},{"name":"c","stage":"s","start_us":5000,"duration_us":5000},{"name":"d","stage":"s","start_us":8000,"duration_us":1000}]}"#,
    )
    .unwrap();
    let p = trace.to_str().unwrap();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let no_limit = run(&["throughput", p, "--json"]);
    assert!(no_limit.status.success());
    assert!(String::from_utf8_lossy(&no_limit.stdout)
        .contains("\"passed\":true,\"span_count\":4,\"wall_clock_ms\":10.000,\"ops_per_sec\":400.000,\"min_ops_per_sec\":null"));

    let pass_text = run(&["throughput", p, "--min-ops-sec", "400"]);
    assert!(pass_text.status.success());
    assert!(String::from_utf8_lossy(&pass_text.stdout)
        .contains("STATUS: PASSED (ops_per_sec=400.000 >= min_ops_per_sec=400.000)"));

    let fail_json = run(&["throughput", p, "--min-ops-sec", "500", "--json"]);
    assert_eq!(fail_json.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&fail_json.stdout)
        .contains("\"passed\":false,\"span_count\":4,\"wall_clock_ms\":10.000,\"ops_per_sec\":400.000,\"min_ops_per_sec\":500.000"));

    let fail_text = run(&["throughput", p, "--min-ops-sec", "500"]);
    assert_eq!(fail_text.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&fail_text.stdout)
        .contains("STATUS: FAILED (ops_per_sec=400.000 < min_ops_per_sec=500.000)"));

    let help = run(&["--help"]);
    assert!(String::from_utf8_lossy(&help.stdout)
        .contains("inferprobe throughput <trace.json> [--min-ops-sec X] [--json]"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_throughput_ndjson_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["in.ndjson", "ch.json", "zr.json", "em.json", "bad.json"]
        .map(|n| tmp.join(format!("inferprobe_tp_err_{n}")));
    let payloads = [
        "{\"name\":\"prep\",\"stage\":\"in\",\"start_us\":0,\"duration_us\":500}\n{\"name\":\"infer\",\"stage\":\"gpu\",\"start_us\":500,\"duration_us\":1500}\n",
        r#"{"traceEvents":[{"name":"a","cat":"c","ph":"X","ts":200,"dur":1000},{"name":"b","cat":"c","ph":"X","ts":1200,"dur":1000}]}"#,
        r#"{"spans":[{"name":"z","stage":"s","start_us":500,"duration_us":0}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in f.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let p: Vec<_> = f.iter().map(|x| x.to_str().unwrap()).collect();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let nd = run(&["throughput", p[0], "--min-ops-sec", "1000", "--json"]);
    assert!(
        nd.status.success()
            && String::from_utf8_lossy(&nd.stdout).contains(
                "\"passed\":true,\"span_count\":2,\"wall_clock_ms\":2.000,\"ops_per_sec\":1000.000"
            )
    );

    let ch = run(&["throughput", p[1], "--json"]);
    assert!(ch.status.success()
        && String::from_utf8_lossy(&ch.stdout)
            .contains("\"passed\":true,\"span_count\":2,\"wall_clock_ms\":2.000,\"ops_per_sec\":1000.000,\"min_ops_per_sec\":null"));

    for bad in [
        &["throughput"][..],
        &["throughput", "missing_tp_56.json"],
        &["throughput", p[2]],
        &["throughput", p[3]],
        &["throughput", p[4]],
        &["throughput", p[0], "--min-ops-sec", "-1"],
        &["throughput", p[0], "--min-ops-sec", "NaN"],
        &["throughput", p[0], "--bogus"],
    ] {
        assert_eq!(run(bad).status.code(), Some(1));
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_cardinality_pass_breach_json_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_cardinality_trace.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"beta","stage":"s","start_us":0,"duration_us":1000},{"name":"infer","stage":"s","start_us":1000,"duration_us":1000},{"name":"alpha","stage":"s","start_us":2000,"duration_us":1000},{"name":"infer","stage":"s","start_us":3000,"duration_us":1000},{"name":"beta","stage":"s","start_us":4000,"duration_us":1000},{"name":"alpha","stage":"s","start_us":5000,"duration_us":1000},{"name":"infer","stage":"s","start_us":6000,"duration_us":1000},{"name":"post","stage":"s","start_us":7000,"duration_us":1000}]}"#,
    )
    .unwrap();
    let p = trace.to_str().unwrap();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let no_limit = run(&["cardinality", p, "--limit", "2", "--json"]);
    assert!(no_limit.status.success());
    assert!(String::from_utf8_lossy(&no_limit.stdout).contains(
        "\"passed\":true,\"total_spans\":8,\"unique_names\":4,\"max_unique\":null,\"limit\":2,\"top_names\":[{\"name\":\"infer\",\"count\":3},{\"name\":\"alpha\",\"count\":2}]"
    ));

    let pass_text = run(&["cardinality", p, "--max-unique", "4", "--limit", "1"]);
    assert!(pass_text.status.success());
    let pass_out = String::from_utf8_lossy(&pass_text.stdout);
    assert!(pass_out.contains("inferprobe cardinality (showing 1/4 unique names, spans=8)"));
    assert!(pass_out.contains("#1       3x infer"));
    assert!(pass_out.contains("STATUS: PASSED (unique_names=4 <= max_unique=4)"));

    let fail_json = run(&["cardinality", p, "--max-unique", "3", "--json"]);
    assert_eq!(fail_json.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&fail_json.stdout)
        .contains("\"passed\":false,\"total_spans\":8,\"unique_names\":4,\"max_unique\":3"));

    let fail_text = run(&["cardinality", p, "--max-unique", "3"]);
    assert_eq!(fail_text.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&fail_text.stdout)
        .contains("STATUS: FAILED (unique_names=4 > max_unique=3)"));

    let help = run(&["--help"]);
    assert!(String::from_utf8_lossy(&help.stdout)
        .contains("inferprobe cardinality <trace.json> [--max-unique N] [--limit M] [--json]"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_cardinality_ndjson_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["in.ndjson", "ch.json", "em.json", "bad.json"]
        .map(|n| tmp.join(format!("inferprobe_card_err_{n}")));
    let payloads = [
        "{\"name\":\"prep\",\"stage\":\"in\",\"start_us\":0,\"duration_us\":500}\n{\"name\":\"infer\",\"stage\":\"gpu\",\"start_us\":500,\"duration_us\":500}\n{\"name\":\"infer\",\"stage\":\"gpu\",\"start_us\":1000,\"duration_us\":500}\n",
        r#"{"traceEvents":[{"name":"a","cat":"c","ph":"X","ts":200,"dur":100},{"name":"b","cat":"c","ph":"X","ts":300,"dur":100},{"name":"b","cat":"c","ph":"X","ts":400,"dur":100}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in f.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let p: Vec<_> = f.iter().map(|x| x.to_str().unwrap()).collect();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let nd = run(&["cardinality", p[0], "--max-unique", "2", "--json"]);
    assert!(
        nd.status.success()
            && String::from_utf8_lossy(&nd.stdout)
                .contains("\"passed\":true,\"total_spans\":3,\"unique_names\":2,\"max_unique\":2,\"limit\":10")
    );

    let ch = run(&["cardinality", p[1], "--json"]);
    assert!(
        ch.status.success()
            && String::from_utf8_lossy(&ch.stdout)
                .contains("\"passed\":true,\"total_spans\":3,\"unique_names\":2,\"max_unique\":null,\"limit\":10")
    );

    for bad in [
        &["cardinality"][..],
        &["cardinality", "missing_card_58.json"],
        &["cardinality", p[2]],
        &["cardinality", p[3]],
        &["cardinality", p[0], "--max-unique", "0"],
        &["cardinality", p[0], "--limit", "0"],
        &["cardinality", p[0], "--bogus"],
    ] {
        assert_eq!(run(bad).status.code(), Some(1));
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_names_pass_fail_json_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_check_names_trace.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":1000,"device":"cpu"},{"name":"debug_fallback_infer","stage":"gpu","start_us":1000,"duration_us":2000,"device":"gpu:0"},{"name":"post","stage":"out","start_us":3000,"duration_us":500,"device":"cpu"}]}"#,
    )
    .unwrap();
    let p = trace.to_str().unwrap();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let pass = run(&["check-names", p, "--forbid", "unparam", "--json"]);
    assert!(pass.status.success());
    assert!(String::from_utf8_lossy(&pass.stdout)
        .contains("\"passed\":true,\"total_spans\":3,\"violation_count\":0,\"patterns\":[\"unparam\"],\"violations\":[]"));

    let pass_text = run(&["check-names", p, "--forbid", "unparam"]);
    assert!(pass_text.status.success());
    assert!(
        String::from_utf8_lossy(&pass_text.stdout).contains("STATUS: PASSED (0/3 spans violated)")
    );

    let fail_json = run(&[
        "check-names",
        p,
        "--forbid",
        "fallback",
        "--forbid",
        "debug",
        "--json",
    ]);
    assert_eq!(fail_json.status.code(), Some(1));
    let j = String::from_utf8_lossy(&fail_json.stdout);
    assert!(j.contains("\"passed\":false,\"total_spans\":3,\"violation_count\":1"));
    assert!(j.contains("\"name\":\"debug_fallback_infer\""));
    assert!(j.contains("\"matched_patterns\":[\"debug\",\"fallback\"]"));

    let fail_text = run(&["check-names", p, "--forbid", "debug"]);
    assert_eq!(fail_text.status.code(), Some(1));
    let t = String::from_utf8_lossy(&fail_text.stdout);
    assert!(t.contains("[FAIL] #1 debug_fallback_infer [stage=gpu, device=gpu:0]: matched [debug]"));
    assert!(t.contains("STATUS: FAILED (1/3 spans violated)"));

    let help = run(&["--help"]);
    assert!(String::from_utf8_lossy(&help.stdout).contains(
        "inferprobe check-names <trace.json> --forbid <pattern> [--forbid <pattern>...] [--json]"
    ));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_check_names_ndjson_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["in.ndjson", "ch.json", "em.json", "bad.json"]
        .map(|n| tmp.join(format!("inferprobe_cn_err_{n}")));
    let payloads = [
        "{\"name\":\"prep\",\"stage\":\"in\",\"start_us\":0,\"duration_us\":500}\n{\"name\":\"tmp_infer\",\"stage\":\"gpu\",\"start_us\":500,\"duration_us\":500}\n",
        r#"{"traceEvents":[{"name":"a","cat":"c","ph":"X","ts":200,"dur":100},{"name":"debug_b","cat":"c","ph":"X","ts":300,"dur":100}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in f.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let p: Vec<_> = f.iter().map(|x| x.to_str().unwrap()).collect();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let nd = run(&["check-names", p[0], "--forbid", "tmp_", "--json"]);
    assert_eq!(nd.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&nd.stdout)
        .contains("\"passed\":false,\"total_spans\":2,\"violation_count\":1"));

    let ch = run(&["check-names", p[1], "--forbid", "unparam", "--json"]);
    assert!(ch.status.success());
    assert!(String::from_utf8_lossy(&ch.stdout)
        .contains("\"passed\":true,\"total_spans\":2,\"violation_count\":0"));

    for bad in [
        &["check-names"][..],
        &["check-names", "missing_cn_60.json", "--forbid", "dbg"],
        &["check-names", p[2], "--forbid", "dbg"],
        &["check-names", p[3], "--forbid", "dbg"],
        &["check-names", p[0]],
        &["check-names", p[0], "--forbid", "   "],
        &["check-names", p[0], "--forbid", "dbg", "--bogus"],
    ] {
        assert_eq!(run(bad).status.code(), Some(1));
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_sample_out_json_text_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let trace = tmp.join("inferprobe_sample_in.json");
    let out = tmp.join("inferprobe_sample_out.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":500,"device":"cpu","rss_kb":1024},{"name":"layer0","stage":"gpu","start_us":500,"duration_us":1500,"device":"gpu:0","rss_kb":4096},{"name":"layer1","stage":"gpu","start_us":2000,"duration_us":2500,"device":"gpu:0","rss_kb":8192},{"name":"post","stage":"out","start_us":4500,"duration_us":1000,"device":"cpu","rss_kb":2048}]}"#,
    )
    .unwrap();
    let (p, out_p) = (trace.to_str().unwrap(), out.to_str().unwrap());
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let json_cmd = run(&["sample", p, "--every", "2", "--out", out_p, "--json"]);
    assert!(json_cmd.status.success());
    let j = String::from_utf8_lossy(&json_cmd.stdout);
    assert!(
        j.contains("\"total_spans\":4,\"sampled_spans\":2,\"every\":2,\"total_duration_ms\":3.000")
    );
    let saved = std::fs::read_to_string(&out).unwrap();
    assert!(saved.starts_with('[') && saved.ends_with(']'));
    assert!(saved.find("\"name\":\"prep\"").unwrap() < saved.find("\"name\":\"layer1\"").unwrap());
    assert!(saved.contains("\"device\":\"gpu:0\",\"rss_kb\":8192") && !saved.contains("layer0"));
    assert!(
        String::from_utf8_lossy(&run(&["top", out_p, "--json"]).stdout)
            .contains("\"total_spans\":2")
    );

    let text_cmd = run(&["sample", p, "--every", "3"]);
    assert!(text_cmd.status.success());
    let t = String::from_utf8_lossy(&text_cmd.stdout);
    assert!(t.contains("inferprobe sample (sampled=2/4, every=3, total_duration_ms=1.500)"));
    assert!(t.contains("#1 prep") && t.contains("#2 post") && !t.contains("layer0"));
    assert!(String::from_utf8_lossy(&run(&["--help"]).stdout)
        .contains("inferprobe sample <trace.json> --every N [--out <path>] [--json]"));
    let _ = [trace, out].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_sample_ndjson_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["in.ndjson", "ch.json", "em.json", "bad.json", "out.json"]
        .map(|n| tmp.join(format!("inferprobe_sample_err_{n}")));
    let payloads = [
        "{\"name\":\"s0\",\"stage\":\"in\",\"start_us\":0,\"duration_us\":500}\n{\"name\":\"s1\",\"stage\":\"gpu\",\"start_us\":500,\"duration_us\":1500}\n{\"name\":\"s2\",\"stage\":\"out\",\"start_us\":2000,\"duration_us\":500}\n",
        r#"{"traceEvents":[{"name":"a","cat":"c","ph":"X","ts":100,"dur":200},{"name":"b","cat":"c","ph":"X","ts":300,"dur":300}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in f.iter().take(4).zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let p: Vec<_> = f.iter().map(|x| x.to_str().unwrap()).collect();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let nd = run(&["sample", p[0], "--every", "2", "--out", p[4]]);
    assert!(nd.status.success());
    let nd_out = String::from_utf8_lossy(&nd.stdout);
    assert!(nd_out.contains("sampled=2/3, every=2") && nd_out.contains("Sampled trace saved to"));

    let ch = run(&["sample", p[1], "--every", "2", "--json"]);
    assert!(ch.status.success());
    assert!(String::from_utf8_lossy(&ch.stdout)
        .contains("\"total_spans\":2,\"sampled_spans\":1,\"every\":2"));

    for bad in [
        &["sample"][..],
        &["sample", p[0]],
        &["sample", "missing_sample_62.json", "--every", "2"],
        &["sample", p[2], "--every", "2"],
        &["sample", p[3], "--every", "2"],
        &["sample", p[0], "--every", "0"],
        &["sample", p[0], "--every", "-1"],
        &["sample", p[0], "--every", "2", "--bogus"],
    ] {
        assert_eq!(run(bad).status.code(), Some(1));
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_order_pass_fail_json_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let ok_f = tmp.join("inferprobe_check_order_ok.json");
    let bad_f = tmp.join("inferprobe_check_order_bad.json");
    std::fs::write(&ok_f, r#"{"spans":[{"name":"a","stage":"in","start_us":0,"duration_us":100},{"name":"b","stage":"gpu","start_us":100,"duration_us":200},{"name":"c","stage":"out","start_us":100,"duration_us":50}]}"#).unwrap();
    std::fs::write(&bad_f, r#"{"spans":[{"name":"a","stage":"in","start_us":0,"duration_us":100},{"name":"b","stage":"gpu","start_us":1000,"duration_us":200},{"name":"skew","stage":"out","start_us":500,"duration_us":50}]}"#).unwrap();
    let (ok_p, bad_p) = (ok_f.to_str().unwrap(), bad_f.to_str().unwrap());
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let pass_json = run(&["check-order", ok_p, "--json"]);
    assert!(pass_json.status.success());
    assert!(String::from_utf8_lossy(&pass_json.stdout)
        .contains("\"passed\":true,\"total_spans\":3,\"violation_count\":0,\"violations\":[]"));

    let pass_text = run(&["check-order", ok_p]);
    assert!(pass_text.status.success());
    assert!(String::from_utf8_lossy(&pass_text.stdout)
        .contains("STATUS: PASSED (0/3 spans out of order)"));

    let fail_json = run(&["check-order", bad_p, "--json"]);
    assert_eq!(fail_json.status.code(), Some(1));
    let j = String::from_utf8_lossy(&fail_json.stdout);
    assert!(j.contains("\"passed\":false,\"total_spans\":3,\"violation_count\":1"));
    assert!(j.contains("\"index\":2,\"name\":\"skew\",\"start_us\":500,\"prev_start_us\":1000"));

    let fail_text = run(&["check-order", bad_p]);
    assert_eq!(fail_text.status.code(), Some(1));
    let t = String::from_utf8_lossy(&fail_text.stdout);
    assert!(t.contains("[FAIL] #2 skew: start_us 500 < prev_start_us 1000"));
    assert!(t.contains("STATUS: FAILED (1/3 spans out of order)"));

    let help = run(&["--help"]);
    assert!(String::from_utf8_lossy(&help.stdout)
        .contains("inferprobe check-order <trace.json> [--json]"));
    let _ = [ok_f, bad_f].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_order_ndjson_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["in.ndjson", "ch.json", "em.json", "bad.json"]
        .map(|n| tmp.join(format!("inferprobe_co_err_{n}")));
    let payloads = [
        "{\"name\":\"prep\",\"stage\":\"in\",\"start_us\":200,\"duration_us\":500}\n{\"name\":\"skew\",\"stage\":\"gpu\",\"start_us\":100,\"duration_us\":500}\n",
        r#"{"traceEvents":[{"name":"a","cat":"c","ph":"X","ts":200,"dur":100},{"name":"b","cat":"c","ph":"X","ts":300,"dur":100}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in f.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let p: Vec<_> = f.iter().map(|x| x.to_str().unwrap()).collect();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let nd = run(&["check-order", p[0], "--json"]);
    assert_eq!(nd.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&nd.stdout)
        .contains("\"passed\":false,\"total_spans\":2,\"violation_count\":1"));

    let ch = run(&["check-order", p[1], "--json"]);
    assert!(ch.status.success());
    assert!(String::from_utf8_lossy(&ch.stdout)
        .contains("\"passed\":true,\"total_spans\":2,\"violation_count\":0"));

    for bad in [
        &["check-order"][..],
        &["check-order", "missing_co_64.json"],
        &["check-order", p[2]],
        &["check-order", p[3]],
        &["check-order", p[1], "--json", "--json"],
        &["check-order", p[1], "--bogus"],
        &["check-order", p[0], p[1]],
    ] {
        assert_eq!(run(bad).status.code(), Some(1));
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_sort_trace_out_json_text_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let trace = tmp.join("inferprobe_sort_in.json");
    let out = tmp.join("inferprobe_sort_out.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":100,"device":"cpu","rss_kb":512},{"name":"b","stage":"gpu","start_us":500,"duration_us":400,"device":"gpu:0","rss_kb":4096},{"name":"post","stage":"out","start_us":2000,"duration_us":300,"device":"cpu","rss_kb":1024},{"name":"a","stage":"gpu","start_us":500,"duration_us":200,"device":"gpu:0","rss_kb":2048}]}"#,
    )
    .unwrap();
    let (p, out_p) = (trace.to_str().unwrap(), out.to_str().unwrap());
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let json_cmd = run(&["sort-trace", p, "--out", out_p, "--json"]);
    assert!(json_cmd.status.success());
    let j = String::from_utf8_lossy(&json_cmd.stdout);
    assert!(j.contains("\"total_spans\":4,\"reordered_count\":3,\"was_already_sorted\":false"));
    let saved = std::fs::read_to_string(&out).unwrap();
    assert!(saved.starts_with('[') && saved.ends_with(']'));
    assert!(saved.find("\"name\":\"prep\"").unwrap() < saved.find("\"name\":\"a\"").unwrap());
    assert!(saved.find("\"name\":\"a\"").unwrap() < saved.find("\"name\":\"b\"").unwrap());
    assert!(saved.find("\"name\":\"b\"").unwrap() < saved.find("\"name\":\"post\"").unwrap());
    assert!(
        String::from_utf8_lossy(&run(&["check-order", out_p, "--json"]).stdout)
            .contains("\"passed\":true,\"total_spans\":4,\"violation_count\":0")
    );

    let text_cmd = run(&["sort-trace", out_p]);
    assert!(text_cmd.status.success());
    let t = String::from_utf8_lossy(&text_cmd.stdout);
    assert!(t.contains("inferprobe sort-trace (spans=4, reordered=0, already_sorted=true)"));
    assert!(t.contains("#2 a") && t.contains("#3 b"));
    assert!(String::from_utf8_lossy(&run(&["--help"]).stdout)
        .contains("inferprobe sort-trace <trace.json> [--out <path>] [--json]"));
    let _ = [trace, out].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_sort_trace_ndjson_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["in.ndjson", "ch.json", "em.json", "bad.json", "out.json"]
        .map(|n| tmp.join(format!("inferprobe_sort_err_{n}")));
    let payloads = [
        "{\"name\":\"late\",\"stage\":\"out\",\"start_us\":300,\"duration_us\":100}\n{\"name\":\"early\",\"stage\":\"in\",\"start_us\":100,\"duration_us\":200}\n",
        r#"{"traceEvents":[{"name":"z","cat":"c","ph":"X","ts":400,"dur":100},{"name":"a","cat":"c","ph":"X","ts":100,"dur":100}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in f.iter().take(4).zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let p: Vec<_> = f.iter().map(|x| x.to_str().unwrap()).collect();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let nd = run(&["sort-trace", p[0], "--out", p[4]]);
    assert!(nd.status.success());
    let nd_out = String::from_utf8_lossy(&nd.stdout);
    assert!(nd_out.contains("reordered=2, already_sorted=false"));
    assert!(nd_out.contains("Sorted trace saved to"));

    let ch = run(&["sort-trace", p[1], "--json"]);
    assert!(ch.status.success());
    assert!(String::from_utf8_lossy(&ch.stdout)
        .contains("\"total_spans\":2,\"reordered_count\":2,\"was_already_sorted\":false"));

    for bad in [
        &["sort-trace"][..],
        &["sort-trace", "missing_sort_66.json"],
        &["sort-trace", p[2]],
        &["sort-trace", p[3]],
        &["sort-trace", p[1], "--json", "--json"],
        &["sort-trace", p[1], "--out"],
        &["sort-trace", p[1], "--bogus"],
        &["sort-trace", p[0], p[1]],
    ] {
        assert_eq!(run(bad).status.code(), Some(1));
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_span_histogram_json_text_bins_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_span_hist_trace.json");
    let body = concat!(
        r#"{"spans":["#,
        r#"{"name":"prep","stage":"in","start_us":0,"duration_us":9000,"device":"cpu","rss_kb":512},"#,
        r#"{"name":"infer","stage":"m","start_us":100,"duration_us":1000,"device":"gpu:0","rss_kb":1024},"#,
        r#"{"name":"infer","stage":"m","start_us":200,"duration_us":2000,"device":"gpu:0","rss_kb":1024},"#,
        r#"{"name":"infer","stage":"m","start_us":300,"duration_us":3000,"device":"gpu:0","rss_kb":1024},"#,
        r#"{"name":"infer","stage":"m","start_us":400,"duration_us":4000,"device":"gpu:0","rss_kb":1024},"#,
        r#"{"name":"infer","stage":"m","start_us":500,"duration_us":5000,"device":"gpu:0","rss_kb":1024}]}"#,
    );
    std::fs::write(&trace, body).unwrap();
    let tr = trace.to_str().unwrap();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let text_cmd = run(&["span-histogram", tr, "--name", "infer"]);
    assert!(text_cmd.status.success());
    let t = String::from_utf8_lossy(&text_cmd.stdout);
    assert!(t.contains("inferprobe span-histogram name=infer count=5"));
    assert!(t.contains("p50=3.000ms") && t.contains("histogram:\n") && t.contains('#'));

    let json_cmd = run(&[
        "span-histogram",
        tr,
        "--name",
        "infer",
        "--bins",
        "2",
        "--json",
    ]);
    assert!(json_cmd.status.success());
    let j = String::from_utf8_lossy(&json_cmd.stdout);
    assert!(j.contains(r#""name":"infer","count":5,"min_ms":1.000,"p50_ms":3.000"#));
    assert!(j.contains(r#""p95_ms":4.800,"p99_ms":4.960,"max_ms":5.000"#));
    assert_eq!(j.matches("\"lower_ms\":").count(), 2);

    assert!(String::from_utf8_lossy(&run(&["--help"]).stdout)
        .contains("inferprobe span-histogram <trace.json> --name <span_name> [--bins N] [--json]"));
    let _ = std::fs::remove_file(trace);
}

#[test]
fn test_cli_span_histogram_ndjson_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["in.ndjson", "ch.json", "em.json", "bad.json"]
        .map(|n| tmp.join(format!("inferprobe_span_hist_err_{n}")));
    let payloads = [
        "{\"name\":\"rpc\",\"stage\":\"net\",\"start_us\":0,\"duration_us\":1000}\n{\"name\":\"rpc\",\"stage\":\"net\",\"start_us\":100,\"duration_us\":3000}\n{\"name\":\"other\",\"stage\":\"io\",\"start_us\":200,\"duration_us\":9000}\n",
        r#"{"traceEvents":[{"name":"kern","cat":"gpu","ph":"X","ts":0,"dur":2000},{"name":"kern","cat":"gpu","ph":"X","ts":200,"dur":6000}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in f.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let p: Vec<_> = f.iter().map(|x| x.to_str().unwrap()).collect();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let nd = run(&["span-histogram", p[0], "--name", "rpc", "--json"]);
    assert!(nd.status.success());
    assert!(String::from_utf8_lossy(&nd.stdout)
        .contains(r#""name":"rpc","count":2,"min_ms":1.000,"p50_ms":2.000"#));

    let ch = run(&["span-histogram", p[1], "--name", "kern", "--bins", "3"]);
    assert!(ch.status.success());
    assert!(
        String::from_utf8_lossy(&ch.stdout).contains("inferprobe span-histogram name=kern count=2")
    );

    for bad in [
        &["span-histogram"][..],
        &["span-histogram", p[0]],
        &[
            "span-histogram",
            "missing_span_hist_68.json",
            "--name",
            "rpc",
        ],
        &["span-histogram", p[2], "--name", "rpc"],
        &["span-histogram", p[3], "--name", "rpc"],
        &["span-histogram", p[0], "--name", "nonexistent"],
        &["span-histogram", p[0], "--name", "rpc", "--bins", "0"],
        &["span-histogram", p[0], "--name", "rpc", "--json", "--json"],
        &["span-histogram", p[0], "--name", "rpc", "--bogus"],
        &["span-histogram", p[0], p[1], "--name", "rpc"],
    ] {
        assert_eq!(run(bad).status.code(), Some(1));
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_gap_pass_fail_json_text_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_check_gap_trace.json");
    let body = concat!(
        r#"{"spans":["#,
        r#"{"name":"a","stage":"in","start_us":0,"duration_us":1500},"#,
        r#"{"name":"b","stage":"gpu","start_us":1000,"duration_us":1500},"#,
        r#"{"name":"c","stage":"gpu","start_us":4500,"duration_us":500},"#,
        r#"{"name":"d","stage":"out","start_us":8000,"duration_us":500}]}"#,
    );
    std::fs::write(&trace, body).unwrap();
    let tr = trace.to_str().unwrap();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let pj = run(&["check-gap", tr, "--max-gap-ms", "3.0", "--json"]);
    assert!(pj.status.success());
    assert!(String::from_utf8_lossy(&pj.stdout)
        .contains(r#""passed":true,"total_spans":4,"gap_count":2,"max_gap_ms":3.000,"max_observed_gap_ms":3.000,"exceeding_gap_count":0,"exceeding_gaps":[]"#));

    let pt = run(&["check-gap", tr, "--max-gap-ms", "3.0"]);
    assert!(pt.status.success());
    assert!(String::from_utf8_lossy(&pt.stdout).contains(
        "STATUS: PASSED (max_observed_gap_ms=3.000ms <= max_gap_ms=3.000ms, 0/2 gaps exceeded)"
    ));

    let fj = run(&["check-gap", tr, "--max-gap-ms", "1.5", "--json"]);
    assert_eq!(fj.status.code(), Some(1));
    let j = String::from_utf8_lossy(&fj.stdout);
    assert!(j.contains(r#""passed":false,"total_spans":4,"gap_count":2,"max_gap_ms":1.500,"max_observed_gap_ms":3.000,"exceeding_gap_count":2"#));
    assert!(j.contains(r#""exceeding_gaps":[{"rank":1,"start_us":5000,"end_us":8000,"gap_ms":3.000},{"rank":2,"start_us":2500,"end_us":4500,"gap_ms":2.000}]"#));

    let ft = run(&["check-gap", tr, "--max-gap-ms", "1.5"]);
    assert_eq!(ft.status.code(), Some(1));
    let t = String::from_utf8_lossy(&ft.stdout);
    assert!(t.contains("[FAIL] #1 3.000ms [5000..8000us] > 1.500ms"));
    assert!(t.contains(
        "STATUS: FAILED (max_observed_gap_ms=3.000ms > max_gap_ms=1.500ms, 2/2 gaps exceeded)"
    ));

    assert!(String::from_utf8_lossy(&run(&["--help"]).stdout)
        .contains("inferprobe check-gap <trace.json> --max-gap-ms X [--json]"));
    let _ = std::fs::remove_file(trace);
}

#[test]
fn test_cli_check_gap_ndjson_chrome_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["in.ndjson", "ch.json", "em.json", "bad.json"]
        .map(|n| tmp.join(format!("inferprobe_check_gap_err_{n}")));
    let payloads = [
        "{\"name\":\"prep\",\"stage\":\"in\",\"start_us\":0,\"duration_us\":500}\n{\"name\":\"gpu\",\"stage\":\"m\",\"start_us\":2500,\"duration_us\":500}\n",
        r#"{"traceEvents":[{"name":"a","cat":"c","ph":"X","ts":0,"dur":200},{"name":"b","cat":"c","ph":"X","ts":200,"dur":200}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (p, s) in f.iter().zip(payloads) {
        std::fs::write(p, s).unwrap();
    }
    let p: Vec<_> = f.iter().map(|x| x.to_str().unwrap()).collect();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let nd = run(&["check-gap", p[0], "--max-gap-ms", "1.0", "--json"]);
    assert_eq!(nd.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&nd.stdout)
        .contains(r#""passed":false,"total_spans":2,"gap_count":1,"max_gap_ms":1.000,"max_observed_gap_ms":2.000,"exceeding_gap_count":1"#));

    let ch = run(&["check-gap", p[1], "--max-gap-ms", "0", "--json"]);
    assert!(ch.status.success());
    assert!(String::from_utf8_lossy(&ch.stdout)
        .contains(r#""passed":true,"total_spans":2,"gap_count":0,"max_gap_ms":0.000,"max_observed_gap_ms":0.000,"exceeding_gap_count":0"#));

    for bad in [
        &["check-gap"][..],
        &["check-gap", p[0]],
        &[
            "check-gap",
            "missing_check_gap_70.json",
            "--max-gap-ms",
            "5",
        ],
        &["check-gap", p[2], "--max-gap-ms", "5"],
        &["check-gap", p[3], "--max-gap-ms", "5"],
        &["check-gap", p[0], "--max-gap-ms", "-1"],
        &["check-gap", p[0], "--max-gap-ms", "NaN"],
        &["check-gap", p[0], "--max-gap-ms", "1", "--max-gap-ms", "2"],
        &["check-gap", p[0], "--max-gap-ms", "1", "--json", "--json"],
        &["check-gap", p[0], "--max-gap-ms", "1", "--bogus"],
        &["check-gap", p[0], p[1], "--max-gap-ms", "1"],
    ] {
        assert_eq!(
            run(bad).status.code(),
            Some(1),
            "expected exit 1 for {bad:?}"
        );
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_total_pass_fail_json_text_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_check_total_trace.json");
    let body = concat!(
        r#"{"spans":["#,
        r#"{"name":"a","stage":"in","start_us":0,"duration_us":1500},"#,
        r#"{"name":"b","stage":"gpu","start_us":1000,"duration_us":1500},"#,
        r#"{"name":"c","stage":"out","start_us":3500,"duration_us":1000}]}"#,
    );
    std::fs::write(&trace, body).unwrap();
    let tr = trace.to_str().unwrap();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let pj = run(&["check-total", tr, "--max-total-ms", "4.0", "--json"]);
    assert!(pj.status.success());
    assert!(String::from_utf8_lossy(&pj.stdout)
        .contains(r#""passed":true,"span_count":3,"total_duration_ms":4.000,"wall_clock_ms":4.500,"max_total_ms":4.000"#));

    let pt = run(&["check-total", tr, "--max-total-ms", "4.0"]);
    assert!(pt.status.success());
    let ptext = String::from_utf8_lossy(&pt.stdout);
    assert!(ptext.contains(
        "inferprobe check-total (spans=3, total_duration_ms=4.000ms, wall_clock_ms=4.500ms, max_total_ms=4.000ms)"
    ));
    assert!(ptext.contains("STATUS: PASSED (total_duration_ms=4.000ms <= max_total_ms=4.000ms)"));

    let fj = run(&["check-total", tr, "--max-total-ms", "3.5", "--json"]);
    assert_eq!(fj.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&fj.stdout)
        .contains(r#""passed":false,"span_count":3,"total_duration_ms":4.000,"wall_clock_ms":4.500,"max_total_ms":3.500"#));

    let ft = run(&["check-total", tr, "--max-total-ms", "3.5"]);
    assert_eq!(ft.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&ft.stdout)
        .contains("STATUS: FAILED (total_duration_ms=4.000ms > max_total_ms=3.500ms)"));

    assert!(String::from_utf8_lossy(&run(&["--help"]).stdout)
        .contains("inferprobe check-total <trace.json> --max-total-ms X [--json]"));
    let _ = std::fs::remove_file(trace);
}

#[test]
fn test_cli_check_total_ndjson_and_chrome() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let (ndjson, chrome) = (
        tmp.join("inferprobe_check_total_in.ndjson"),
        tmp.join("inferprobe_check_total_ch.json"),
    );
    std::fs::write(&ndjson, "{\"name\":\"prep\",\"stage\":\"in\",\"start_us\":0,\"duration_us\":1500}\n{\"name\":\"gpu\",\"stage\":\"m\",\"start_us\":1500,\"duration_us\":2000}\n").unwrap();
    std::fs::write(&chrome, r#"{"traceEvents":[{"name":"a","cat":"c","ph":"X","ts":0,"dur":0},{"name":"b","cat":"c","ph":"X","ts":0,"dur":0}]}"#).unwrap();

    let nd = Command::new(bin)
        .args([
            "check-total",
            ndjson.to_str().unwrap(),
            "--max-total-ms",
            "3.0",
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(nd.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&nd.stdout)
        .contains(r#""passed":false,"span_count":2,"total_duration_ms":3.500,"wall_clock_ms":3.500,"max_total_ms":3.000"#));

    let ch = Command::new(bin)
        .args([
            "check-total",
            chrome.to_str().unwrap(),
            "--max-total-ms",
            "0",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(ch.status.success());
    assert!(String::from_utf8_lossy(&ch.stdout)
        .contains(r#""passed":true,"span_count":2,"total_duration_ms":0.000,"wall_clock_ms":0.000,"max_total_ms":0.000"#));

    let _ = [ndjson, chrome].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_total_error_cases() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["ok.json", "em.json", "bad.json"].map(|n| tmp.join(format!("inferprobe_ct_{n}")));
    let raw = [
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":100}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (path, body) in f.iter().zip(raw) {
        std::fs::write(path, body).unwrap();
    }
    let p: Vec<_> = f.iter().map(|x| x.to_str().unwrap()).collect();
    let m = "--max-total-ms";
    for args in [
        &["check-total"][..],
        &["check-total", p[0]],
        &["check-total", "missing_ct_72.json", m, "5"],
        &["check-total", p[1], m, "5"],
        &["check-total", p[2], m, "5"],
        &["check-total", p[0], m, "-1"],
        &["check-total", p[0], m, "NaN"],
        &["check-total", p[0], m, "1", m, "2"],
        &["check-total", p[0], m, "1", "--json", "--json"],
        &["check-total", p[0], m, "1", "--bogus"],
        &["check-total", p[0], p[1], m, "1"],
    ] {
        assert_eq!(
            Command::new(bin).args(args).status().unwrap().code(),
            Some(1)
        );
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_count_pass_fail_json_text_and_help() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_check_count_trace.json");
    let body = concat!(
        r#"{"spans":["#,
        r#"{"name":"a","stage":"in","start_us":0,"duration_us":1000},"#,
        r#"{"name":"b","stage":"gpu","start_us":1000,"duration_us":1500},"#,
        r#"{"name":"c","stage":"out","start_us":2500,"duration_us":500}]}"#,
    );
    std::fs::write(&trace, body).unwrap();
    let tr = trace.to_str().unwrap();
    let run = |a: &[&str]| Command::new(bin).args(a).output().unwrap();

    let pj = run(&["check-count", tr, "--min", "2", "--max", "4", "--json"]);
    assert!(pj.status.success());
    assert_eq!(
        String::from_utf8_lossy(&pj.stdout).trim(),
        r#"{"passed":true,"span_count":3,"min_count":2,"max_count":4}"#
    );

    let pt = run(&["check-count", tr, "--min", "2", "--max", "4"]);
    assert!(pt.status.success());
    let ptext = String::from_utf8_lossy(&pt.stdout);
    assert!(ptext.contains("inferprobe check-count (spans=3, min=2, max=4)"));
    assert!(ptext.contains("STATUS: PASSED (min=2 <= span_count=3 <= max=4)"));

    let low = run(&["check-count", tr, "--min", "5", "--json"]);
    assert_eq!(low.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&low.stdout).trim(),
        r#"{"passed":false,"span_count":3,"min_count":5,"max_count":null}"#
    );

    let high = run(&["check-count", tr, "--max", "2"]);
    assert_eq!(high.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&high.stdout).contains("STATUS: FAILED (span_count=3 > max=2)"));

    assert!(String::from_utf8_lossy(&run(&["--help"]).stdout)
        .contains("inferprobe check-count <trace.json> [--min N] [--max M] [--json]"));
    let _ = std::fs::remove_file(trace);
}

#[test]
fn test_cli_check_count_ndjson_and_chrome() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let (ndjson, chrome) = (
        tmp.join("inferprobe_check_count_in.ndjson"),
        tmp.join("inferprobe_check_count_ch.json"),
    );
    std::fs::write(&ndjson, "{\"name\":\"prep\",\"stage\":\"in\",\"start_us\":0,\"duration_us\":500}\n{\"name\":\"gpu\",\"stage\":\"m\",\"start_us\":500,\"duration_us\":1500}\n").unwrap();
    std::fs::write(&chrome, r#"{"traceEvents":[{"name":"a","cat":"c","ph":"X","ts":0,"dur":100},{"name":"b","cat":"c","ph":"X","ts":100,"dur":100}]}"#).unwrap();

    let nd = Command::new(bin)
        .args([
            "check-count",
            ndjson.to_str().unwrap(),
            "--min",
            "2",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(nd.status.success());
    assert_eq!(
        String::from_utf8_lossy(&nd.stdout).trim(),
        r#"{"passed":true,"span_count":2,"min_count":2,"max_count":null}"#
    );

    let ch_fail = Command::new(bin)
        .args([
            "check-count",
            chrome.to_str().unwrap(),
            "--max",
            "1",
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(ch_fail.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&ch_fail.stdout).trim(),
        r#"{"passed":false,"span_count":2,"min_count":null,"max_count":1}"#
    );

    let ch_exact = Command::new(bin)
        .args([
            "check-count",
            chrome.to_str().unwrap(),
            "--min",
            "2",
            "--max",
            "2",
        ])
        .output()
        .unwrap();
    assert!(ch_exact.status.success());

    let _ = [ndjson, chrome].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_count_error_cases() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["ok.json", "em.json", "bad.json"].map(|n| tmp.join(format!("inferprobe_cc_{n}")));
    let raw = [
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":100}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (path, body) in f.iter().zip(raw) {
        std::fs::write(path, body).unwrap();
    }
    let p: Vec<_> = f.iter().map(|x| x.to_str().unwrap()).collect();
    for args in [
        &["check-count"][..],
        &["check-count", p[0]],
        &["check-count", "missing_cc_74.json", "--min", "1"],
        &["check-count", p[1], "--min", "1"],
        &["check-count", p[2], "--min", "1"],
        &["check-count", p[0], "--min", "0"],
        &["check-count", p[0], "--max", "0"],
        &["check-count", p[0], "--min", "-1"],
        &["check-count", p[0], "--min", "3", "--max", "1"],
        &["check-count", p[0], "--min", "1", "--min", "2"],
        &["check-count", p[0], "--max", "1", "--max", "2"],
        &["check-count", p[0], "--min", "1", "--json", "--json"],
        &["check-count", p[0], "--min", "1", "--bogus"],
        &["check-count", p[0], p[1], "--min", "1"],
    ] {
        assert_eq!(
            Command::new(bin).args(args).status().unwrap().code(),
            Some(1),
            "expected exit 1 for {args:?}"
        );
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_memory_error_cases() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["ok.json", "no_rss.json", "bad.json"].map(|n| tmp.join(format!("inferprobe_cm_{n}")));
    let raw = [
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":100,"rss_kb":2048}]}"#,
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":100,"rss_kb":0}]}"#,
        "{bad",
    ];
    for (path, body) in f.iter().zip(raw) {
        std::fs::write(path, body).unwrap();
    }
    let p: Vec<_> = f.iter().map(|x| x.to_str().unwrap()).collect();
    for args in [
        &["check-memory"][..],
        &["check-memory", p[0]],
        &["check-memory", "missing_cm_82.json", "--max-rss-kb", "4096"],
        &["check-memory", p[1], "--max-rss-kb", "4096"],
        &["check-memory", p[2], "--max-rss-kb", "4096"],
        &["check-memory", p[0], "--max-rss-kb", "-1"],
        &["check-memory", p[0], "--max-growth-kb", "-1"],
        &["check-memory", p[0], "--max-rss-kb", "1024", "--max-rss-kb", "2048"],
        &["check-memory", p[0], "--max-rss-kb", "4096", "--json", "--json"],
        &["check-memory", p[0], "--max-rss-kb", "4096", "--bogus"],
        &["check-memory", p[0], p[1], "--max-rss-kb", "4096"],
    ] {
        assert_eq!(
            Command::new(bin).args(args).status().unwrap().code(),
            Some(1),
            "expected exit 1 for {args:?}"
        );
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_check_names_error_cases() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir();
    let f = ["ok.json", "em.json", "bad.json"].map(|n| tmp.join(format!("inferprobe_cn_{n}")));
    let raw = [
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":100}]}"#,
        r#"{"spans":[]}"#,
        "{bad",
    ];
    for (path, body) in f.iter().zip(raw) {
        std::fs::write(path, body).unwrap();
    }
    let p: Vec<_> = f.iter().map(|x| x.to_str().unwrap()).collect();
    for args in [
        &["check-names"][..],
        &["check-names", p[0]],
        &["check-names", "missing_cn_82.json", "--forbid", "dbg"],
        &["check-names", p[1], "--forbid", "dbg"],
        &["check-names", p[2], "--forbid", "dbg"],
        &["check-names", p[0], "--forbid", ""],
        &["check-names", p[0], "--forbid", "   "],
        &["check-names", p[0], "--forbid", "dbg", "--json", "--json"],
        &["check-names", p[0], "--forbid", "dbg", "--bogus"],
        &["check-names", p[0], p[1], "--forbid", "dbg"],
    ] {
        assert_eq!(
            Command::new(bin).args(args).status().unwrap().code(),
            Some(1),
            "expected exit 1 for {args:?}"
        );
    }
    let _ = f.iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_validate_json_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_validate_json.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":1000}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["validate", trace.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("\"valid\":true") && s.contains("\"span_count\":1"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_validate_text_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_validate_text.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"infer","stage":"gpu","start_us":0,"duration_us":2000}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["validate", trace.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("VALID") || s.contains("valid"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_validate_empty_trace() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_validate_empty.json");
    std::fs::write(&trace, r#"{"spans":[]}"#).unwrap();
    let out = Command::new(bin)
        .args(["validate", trace.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_validate_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    for args in [
        &["validate"][..],
        &["validate", "missing_validate_file.json"],
        &["validate", "missing_validate_file.json", "--bogus"],
    ] {
        assert_eq!(Command::new(bin).args(args).status().unwrap().code(), Some(1));
    }
}

#[test]
fn test_cli_summary_json_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_summary_json.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":1000}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["summary", trace.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("\"span_count\":1") || s.contains("\"total_spans\":1"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_summary_text_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_summary_text.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"infer","stage":"gpu","start_us":0,"duration_us":2500}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["summary", trace.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("inferprobe summary") || s.contains("2.500"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_summary_multi_span_aggregation() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_summary_multi.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"in","start_us":0,"duration_us":1000},{"name":"b","stage":"gpu","start_us":1000,"duration_us":3000}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["summary", trace.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("4.000") || s.contains("\"total_duration_ms\":4"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_summary_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    for args in [
        &["summary"][..],
        &["summary", "missing_summary_file.json"],
        &["summary", "missing_summary_file.json", "--bogus"],
    ] {
        assert_eq!(Command::new(bin).args(args).status().unwrap().code(), Some(1));
    }
}

#[test]
fn test_cli_tail_latency_json_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_tail_json.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"in","start_us":0,"duration_us":1000},{"name":"b","stage":"gpu","start_us":1000,"duration_us":5000}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["tail-latency", trace.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("\"p99_ms\"") || s.contains("\"spans\""));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_tail_latency_text_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_tail_text.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"slow_op","stage":"gpu","start_us":0,"duration_us":4500}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["tail-latency", trace.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("slow_op") && s.contains("4.500"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_tail_latency_limit_flag() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_tail_limit.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"fast","stage":"in","start_us":0,"duration_us":100},{"name":"mid","stage":"in","start_us":100,"duration_us":500},{"name":"slow","stage":"gpu","start_us":600,"duration_us":2000}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["tail-latency", trace.to_str().unwrap(), "--limit", "1", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("slow") && !s.contains("fast"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_tail_latency_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    for args in [
        &["tail-latency"][..],
        &["tail-latency", "missing_tail_file.json"],
        &["tail-latency", "missing_tail_file.json", "--bogus"],
    ] {
        assert_eq!(Command::new(bin).args(args).status().unwrap().code(), Some(1));
    }
}

#[test]
fn test_cli_span_histogram_json_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_hist_json.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"infer","stage":"gpu","start_us":0,"duration_us":1000},{"name":"infer","stage":"gpu","start_us":1000,"duration_us":3000}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["span-histogram", trace.to_str().unwrap(), "--name", "infer", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("\"name\":\"infer\"") || s.contains("\"buckets\""));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_span_histogram_text_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_hist_text.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":1500}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["span-histogram", trace.to_str().unwrap(), "--name", "prep"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("prep"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_span_histogram_bins_flag() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_hist_bins.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"op","stage":"gpu","start_us":0,"duration_us":1000},{"name":"op","stage":"gpu","start_us":1000,"duration_us":2000},{"name":"op","stage":"gpu","start_us":3000,"duration_us":3000}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["span-histogram", trace.to_str().unwrap(), "--name", "op", "--bins", "3", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_span_histogram_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    for args in [
        &["span-histogram"][..],
        &["span-histogram", "missing_hist_file.json"],
        &["span-histogram", "missing_hist_file.json", "--name", "op", "--bogus"],
    ] {
        assert_eq!(Command::new(bin).args(args).status().unwrap().code(), Some(1));
    }
}

#[test]
fn test_cli_sort_trace_json_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_sort_json.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"second","stage":"gpu","start_us":200,"duration_us":500},{"name":"first","stage":"in","start_us":50,"duration_us":300}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["sort-trace", trace.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.find("first").unwrap() < s.find("second").unwrap());
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_sort_trace_text_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_sort_text.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"b","stage":"gpu","start_us":200,"duration_us":500},{"name":"a","stage":"in","start_us":50,"duration_us":300}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["sort-trace", trace.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("sort-trace") || s.contains("2"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_sort_trace_out_file() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_sort_in.json");
    let out_file = std::env::temp_dir().join("inferprobe_sort_out.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"late","stage":"gpu","start_us":500,"duration_us":100},{"name":"early","stage":"in","start_us":10,"duration_us":100}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["sort-trace", trace.to_str().unwrap(), "--out", out_file.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let saved = std::fs::read_to_string(&out_file).unwrap();
    assert!(saved.find("early").unwrap() < saved.find("late").unwrap());
    let _ = [trace, out_file].iter().map(std::fs::remove_file).count();
}

#[test]
fn test_cli_sort_trace_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    for args in [
        &["sort-trace"][..],
        &["sort-trace", "missing_sort_file.json"],
        &["sort-trace", "missing_sort_file.json", "--bogus"],
    ] {
        assert_eq!(Command::new(bin).args(args).status().unwrap().code(), Some(1));
    }
}

#[test]
fn test_cli_slice_trace_json_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_slice_json.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"in","start_us":0,"duration_us":100},{"name":"b","stage":"gpu","start_us":500,"duration_us":200}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["slice-trace", trace.to_str().unwrap(), "--start-us", "400", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("\"matched_spans\":1"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_slice_trace_text_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_slice_text.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"op","stage":"gpu","start_us":100,"duration_us":200}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["slice-trace", trace.to_str().unwrap(), "--end-us", "500"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("slice-trace") || s.contains("1/1"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_slice_trace_window_bounds() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let trace = std::env::temp_dir().join("inferprobe_slice_win.json");
    std::fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"in","start_us":0,"duration_us":100},{"name":"b","stage":"gpu","start_us":200,"duration_us":100},{"name":"c","stage":"out","start_us":600,"duration_us":100}]}"#,
    )
    .unwrap();
    let out = Command::new(bin)
        .args(["slice-trace", trace.to_str().unwrap(), "--start-us", "150", "--end-us", "400", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("\"matched_spans\":1"));
    let _ = std::fs::remove_file(&trace);
}

#[test]
fn test_cli_slice_trace_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    for args in [
        &["slice-trace"][..],
        &["slice-trace", "missing_slice_file.json"],
        &["slice-trace", "missing_slice_file.json", "--bogus"],
    ] {
        assert_eq!(Command::new(bin).args(args).status().unwrap().code(), Some(1));
    }
}
