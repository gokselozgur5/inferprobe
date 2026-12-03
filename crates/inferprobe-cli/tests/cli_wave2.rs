//! End-to-end integration tests for Wave 2 CLI subcommands.

use std::fs;
use std::process::Command;

fn get_bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_inferprobe")
}

#[test]
fn test_cli_wave2_ingest_and_report_flow() {
    let tmp = std::env::temp_dir();
    let ndjson_path = tmp.join("wave2_test_spans.ndjson");
    let trace_path = tmp.join("wave2_test_trace.json");
    let report_path = tmp.join("wave2_test_report.html");

    let ndjson_content = "{\"name\":\"conv1\",\"stage\":\"backbone\",\"start_us\":0,\"duration_us\":500,\"device\":\"gpu:0\",\"rss_kb\":32000}\n{\"name\":\"linear\",\"stage\":\"head\",\"start_us\":500,\"duration_us\":200,\"device\":\"gpu:0\",\"rss_kb\":32100}\n";
    fs::write(&ndjson_path, ndjson_content).expect("write ndjson");

    let bin = get_bin_path();

    // 1. Ingest NDJSON to trace JSON
    let status_ingest = Command::new(bin)
        .args([
            "ingest",
            ndjson_path.to_str().unwrap(),
            "--out",
            trace_path.to_str().unwrap(),
        ])
        .status()
        .expect("exec ingest");
    assert!(status_ingest.success());
    assert!(trace_path.exists());

    // 2. Report HTML generation from trace
    let status_report = Command::new(bin)
        .args([
            "report",
            trace_path.to_str().unwrap(),
            "--out",
            report_path.to_str().unwrap(),
        ])
        .status()
        .expect("exec report");
    assert!(status_report.success());
    assert!(report_path.exists());

    let html = fs::read_to_string(&report_path).expect("read report");
    assert!(html.contains("INFERPROBE // EXECUTION REPORT"));
    assert!(html.contains("conv1"));
    assert!(html.contains("linear"));
}

#[test]
fn test_cli_wave2_hw_and_run_flow() {
    let tmp = std::env::temp_dir();
    let run_trace = tmp.join("wave2_run_trace.json");
    let run_html = tmp.join("wave2_run_report.html");

    let bin = get_bin_path();

    // 1. Hardware snapshot
    let output_hw = Command::new(bin).arg("hw").output().expect("exec hw");
    assert!(output_hw.status.success());
    let hw_stdout = String::from_utf8_lossy(&output_hw.stdout);
    assert!(hw_stdout.contains("platform"));
    assert!(hw_stdout.contains("cpu_model"));

    // 2. Run subprocess benchmark with portable command
    let status_run = Command::new(bin)
        .args([
            "run",
            "--iterations",
            "3",
            "--out",
            run_trace.to_str().unwrap(),
            "--html",
            run_html.to_str().unwrap(),
            "--",
            "echo",
            "cli_test",
        ])
        .status()
        .expect("exec run");
    assert!(status_run.success());
    assert!(run_trace.exists());
    assert!(run_html.exists());

    let trace_content = fs::read_to_string(&run_trace).expect("read run trace");
    assert!(trace_content.contains("subprocess"));
}

#[test]
fn test_cli_compare_failures_and_traces() {
    let bin = get_bin_path();
    let tmp_dir = std::env::temp_dir();
    let invalid_json = tmp_dir.join("invalid_metrics.json");
    fs::write(&invalid_json, "{\"hello\": 123}").unwrap();

    // Comparing invalid json with missing metrics must fail closed (exit non-zero)
    let status = Command::new(bin)
        .args([
            "compare",
            invalid_json.to_str().unwrap(),
            invalid_json.to_str().unwrap(),
        ])
        .status()
        .expect("exec compare");
    assert!(!status.success());

    // Comparing trace session files (both spans and traceEvents) must succeed
    let trace1 = tmp_dir.join("trace1.json");
    let trace2 = tmp_dir.join("trace2.json");
    fs::write(
        &trace1,
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":100}]}"#,
    )
    .unwrap();
    fs::write(
        &trace2,
        r#"{"traceEvents":[{"name":"b","cat":"s","ph":"X","ts":0,"dur":110,"args":{}}]}"#,
    )
    .unwrap();

    let status = Command::new(bin)
        .args([
            "compare",
            trace1.to_str().unwrap(),
            trace2.to_str().unwrap(),
            "--max-p99-pct",
            "100.0",
            "--max-mean-pct",
            "100.0",
        ])
        .status()
        .expect("compare traces");
    assert!(status.success());
}

#[test]
fn test_cli_check_gap_e2e_pass_fail_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_check_gap_e2e");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("gap_trace.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":500},{"name":"b","stage":"s","start_us":2500,"duration_us":500}]}"#,
    )
    .unwrap();

    let pass = Command::new(bin)
        .args(["check-gap", trace.to_str().unwrap(), "--max-gap-ms", "2.0"])
        .status()
        .expect("exec check-gap pass");
    assert!(pass.success());

    let fail = Command::new(bin)
        .args(["check-gap", trace.to_str().unwrap(), "--max-gap-ms", "1.0"])
        .status()
        .expect("exec check-gap fail");
    assert!(!fail.success());

    let bad = Command::new(bin)
        .args(["check-gap", trace.to_str().unwrap(), "--max-gap-ms", "-1.0"])
        .status()
        .expect("exec check-gap bad");
    assert!(!bad.success());
}

#[test]
fn test_cli_check_order_e2e_pass_fail_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_check_order_e2e");
    let _ = fs::create_dir_all(&tmp);
    let ordered = tmp.join("ordered.json");
    let unordered = tmp.join("unordered.json");
    fs::write(
        &ordered,
        r#"{"spans":[{"name":"a","stage":"s","start_us":10,"duration_us":5},{"name":"b","stage":"s","start_us":20,"duration_us":5}]}"#,
    )
    .unwrap();
    fs::write(
        &unordered,
        r#"{"spans":[{"name":"a","stage":"s","start_us":20,"duration_us":5},{"name":"b","stage":"s","start_us":10,"duration_us":5}]}"#,
    )
    .unwrap();

    assert!(Command::new(bin)
        .args(["check-order", ordered.to_str().unwrap()])
        .status()
        .expect("exec check-order pass")
        .success());
    assert!(!Command::new(bin)
        .args(["check-order", unordered.to_str().unwrap()])
        .status()
        .expect("exec check-order fail")
        .success());
    assert!(!Command::new(bin)
        .args(["check-order", tmp.join("missing.json").to_str().unwrap()])
        .status()
        .expect("exec check-order missing")
        .success());
}

#[test]
fn test_cli_check_total_e2e_pass_fail_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_check_total_e2e");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("total_trace.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":1500},{"name":"b","stage":"s","start_us":1500,"duration_us":1000}]}"#,
    )
    .unwrap();

    assert!(Command::new(bin)
        .args(["check-total", trace.to_str().unwrap(), "--max-total-ms", "2.5"])
        .status()
        .expect("exec check-total pass")
        .success());
    assert!(!Command::new(bin)
        .args(["check-total", trace.to_str().unwrap(), "--max-total-ms", "2.0"])
        .status()
        .expect("exec check-total fail")
        .success());
    assert!(!Command::new(bin)
        .args(["check-total", trace.to_str().unwrap(), "--max-total-ms", "-0.5"])
        .status()
        .expect("exec check-total bad")
        .success());
}

#[test]
fn test_cli_check_count_e2e_pass_fail_and_errors() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_check_count_e2e");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("count_trace.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":10},{"name":"b","stage":"s","start_us":10,"duration_us":10}]}"#,
    )
    .unwrap();

    assert!(Command::new(bin)
        .args(["check-count", trace.to_str().unwrap(), "--min", "2", "--max", "2"])
        .status()
        .expect("exec check-count pass")
        .success());
    assert!(!Command::new(bin)
        .args(["check-count", trace.to_str().unwrap(), "--min", "3"])
        .status()
        .expect("exec check-count fail")
        .success());
    assert!(!Command::new(bin)
        .args(["check-count", trace.to_str().unwrap()])
        .status()
        .expect("exec check-count missing bounds")
        .success());
}

#[test]
fn test_cli_slice_trace_e2e_pass_and_out_file() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_slice_trace_e2e");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("slice_in.json");
    let out = tmp.join("slice_out.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"s","start_us":10,"duration_us":5},{"name":"b","stage":"s","start_us":50,"duration_us":5}]}"#,
    )
    .unwrap();

    let status = Command::new(bin)
        .args(["slice-trace", trace.to_str().unwrap(), "--start-us", "0", "--end-us", "20", "--out", out.to_str().unwrap(), "--json"])
        .status()
        .expect("exec slice-trace");
    assert!(status.success());
    let written = fs::read_to_string(&out).unwrap();
    assert!(written.contains("\"name\":\"a\"") && !written.contains("\"name\":\"b\""));
}

#[test]
fn test_cli_slice_trace_e2e_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_slice_trace_err");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("slice_err.json");
    fs::write(&trace, r#"{"spans":[{"name":"a","stage":"s","start_us":10,"duration_us":5}]}"#).unwrap();

    assert!(!Command::new(bin)
        .args(["slice-trace", trace.to_str().unwrap()])
        .status()
        .expect("exec slice-trace missing bounds")
        .success());
    assert!(!Command::new(bin)
        .args(["slice-trace", trace.to_str().unwrap(), "--start-us", "50", "--end-us", "10"])
        .status()
        .expect("exec slice-trace inverted bounds")
        .success());
}

#[test]
fn test_cli_sort_trace_e2e_pass_and_out_file() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_sort_trace_e2e");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("sort_in.json");
    let out = tmp.join("sort_out.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"b","stage":"s","start_us":50,"duration_us":5},{"name":"a","stage":"s","start_us":10,"duration_us":5}]}"#,
    )
    .unwrap();

    let status = Command::new(bin)
        .args(["sort-trace", trace.to_str().unwrap(), "--out", out.to_str().unwrap(), "--json"])
        .status()
        .expect("exec sort-trace");
    assert!(status.success());
    let written = fs::read_to_string(&out).unwrap();
    let pos_a = written.find("\"name\":\"a\"").unwrap();
    let pos_b = written.find("\"name\":\"b\"").unwrap();
    assert!(pos_a < pos_b);
}

#[test]
fn test_cli_sort_trace_e2e_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_sort_trace_err");
    let _ = fs::create_dir_all(&tmp);
    let empty_trace = tmp.join("sort_empty.json");
    fs::write(&empty_trace, r#"{"spans":[]}"#).unwrap();

    assert!(!Command::new(bin)
        .args(["sort-trace", empty_trace.to_str().unwrap()])
        .status()
        .expect("exec sort-trace empty")
        .success());
    assert!(!Command::new(bin)
        .args(["sort-trace", tmp.join("missing.json").to_str().unwrap()])
        .status()
        .expect("exec sort-trace missing")
        .success());
}

#[test]
fn test_cli_filter_trace_e2e_pass_and_out_file() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_filter_trace_e2e");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("filter_in.json");
    let out = tmp.join("filter_out.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"fast","stage":"s","start_us":0,"duration_us":100},{"name":"slow","stage":"s","start_us":100,"duration_us":5000}]}"#,
    )
    .unwrap();

    let status = Command::new(bin)
        .args(["filter-trace", trace.to_str().unwrap(), "--min-ms", "2.0", "--out", out.to_str().unwrap(), "--json"])
        .status()
        .expect("exec filter-trace");
    assert!(status.success());
    let written = fs::read_to_string(&out).unwrap();
    assert!(written.contains("\"name\":\"slow\"") && !written.contains("\"name\":\"fast\""));
}

#[test]
fn test_cli_filter_trace_e2e_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_filter_trace_err");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("filter_err.json");
    fs::write(&trace, r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":10}]}"#).unwrap();

    assert!(!Command::new(bin)
        .args(["filter-trace", trace.to_str().unwrap()])
        .status()
        .expect("exec filter-trace missing criteria")
        .success());
    assert!(!Command::new(bin)
        .args(["filter-trace", trace.to_str().unwrap(), "--min-ms", "-1.0"])
        .status()
        .expect("exec filter-trace negative min-ms")
        .success());
}

#[test]
fn test_cli_rename_spans_e2e_pass_and_out_file() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_rename_spans_e2e");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("rename_in.json");
    let out = tmp.join("rename_out.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"v1_prep","stage":"s","start_us":0,"duration_us":10},{"name":"keep","stage":"s","start_us":10,"duration_us":10}]}"#,
    )
    .unwrap();

    let status = Command::new(bin)
        .args(["rename-spans", trace.to_str().unwrap(), "--from", "v1_", "--to", "v2_", "--out", out.to_str().unwrap(), "--json"])
        .status()
        .expect("exec rename-spans");
    assert!(status.success());
    let written = fs::read_to_string(&out).unwrap();
    assert!(written.contains("\"name\":\"v2_prep\"") && written.contains("\"name\":\"keep\""));
}

#[test]
fn test_cli_rename_spans_e2e_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_rename_spans_err");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("rename_err.json");
    fs::write(&trace, r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":10}]}"#).unwrap();

    assert!(!Command::new(bin)
        .args(["rename-spans", trace.to_str().unwrap(), "--from", "", "--to", "x"])
        .status()
        .expect("exec rename-spans empty from")
        .success());
    assert!(!Command::new(bin)
        .args(["rename-spans", trace.to_str().unwrap(), "--from", "a"])
        .status()
        .expect("exec rename-spans missing to")
        .success());
}

#[test]
fn test_cli_sample_e2e_pass_and_out_file() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_sample_e2e");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("sample_in.json");
    let out = tmp.join("sample_out.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"s0","stage":"s","start_us":0,"duration_us":10},{"name":"s1","stage":"s","start_us":10,"duration_us":10},{"name":"s2","stage":"s","start_us":20,"duration_us":10}]}"#,
    )
    .unwrap();

    let status = Command::new(bin)
        .args(["sample", trace.to_str().unwrap(), "--every", "2", "--out", out.to_str().unwrap(), "--json"])
        .status()
        .expect("exec sample");
    assert!(status.success());
    let written = fs::read_to_string(&out).unwrap();
    assert!(written.contains("\"name\":\"s0\"") && !written.contains("\"name\":\"s1\"") && written.contains("\"name\":\"s2\""));
}

#[test]
fn test_cli_sample_e2e_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_sample_err");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("sample_err.json");
    fs::write(&trace, r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":10}]}"#).unwrap();

    assert!(!Command::new(bin)
        .args(["sample", trace.to_str().unwrap(), "--every", "0"])
        .status()
        .expect("exec sample zero every")
        .success());
    assert!(!Command::new(bin)
        .args(["sample", trace.to_str().unwrap()])
        .status()
        .expect("exec sample missing every")
        .success());
}

#[test]
fn test_cli_gaps_e2e_json_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_gaps_json");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("gaps.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":1000},{"name":"b","stage":"s","start_us":6000,"duration_us":1000}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["gaps", trace.to_str().unwrap(), "--json"])
        .output()
        .expect("exec gaps");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"gap_ms\":5.0") || stdout.contains("5"));
}

#[test]
fn test_cli_gaps_e2e_min_gap_and_limit() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_gaps_filter");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("gaps_filter.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":1000},{"name":"b","stage":"s","start_us":3000,"duration_us":1000},{"name":"c","stage":"s","start_us":14000,"duration_us":1000}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["gaps", trace.to_str().unwrap(), "--min-gap-ms", "5", "--limit", "1", "--json"])
        .output()
        .expect("exec gaps filter");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("10") && !stdout.contains("\"a\""));
}

#[test]
fn test_cli_gaps_e2e_text_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_gaps_text");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("gaps_text.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"x","stage":"s","start_us":0,"duration_us":1000},{"name":"y","stage":"s","start_us":4000,"duration_us":1000}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["gaps", trace.to_str().unwrap()])
        .output()
        .expect("exec gaps text");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.trim().is_empty());
}

#[test]
fn test_cli_gaps_e2e_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    assert!(!Command::new(bin)
        .args(["gaps", "/nonexistent/trace_gaps.json"])
        .status()
        .expect("exec gaps missing file")
        .success());
    assert!(!Command::new(bin)
        .args(["gaps"])
        .status()
        .expect("exec gaps missing arg")
        .success());
}

#[test]
fn test_cli_group_by_e2e_json_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_group_by_json");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("group_by.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"op_a","stage":"s","start_us":0,"duration_us":2000},{"name":"op_a","stage":"s","start_us":2000,"duration_us":3000},{"name":"op_b","stage":"s","start_us":5000,"duration_us":1000}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["group-by", trace.to_str().unwrap(), "--json"])
        .output()
        .expect("exec group-by");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("op_a") && stdout.contains("op_b"));
}

#[test]
fn test_cli_group_by_e2e_sort_by_and_limit() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_group_by_sort");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("group_by_sort.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"fast","stage":"s","start_us":0,"duration_us":100},{"name":"fast","stage":"s","start_us":100,"duration_us":100},{"name":"slow","stage":"s","start_us":200,"duration_us":5000}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["group-by", trace.to_str().unwrap(), "--sort-by", "count", "--limit", "1", "--json"])
        .output()
        .expect("exec group-by sort");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("fast") && !stdout.contains("slow"));
}

#[test]
fn test_cli_group_by_e2e_text_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_group_by_text");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("group_by_text.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"alpha","stage":"s","start_us":0,"duration_us":1500}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["group-by", trace.to_str().unwrap()])
        .output()
        .expect("exec group-by text");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("alpha"));
}

#[test]
fn test_cli_group_by_e2e_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    assert!(!Command::new(bin)
        .args(["group-by", "/nonexistent/trace_group_by.json"])
        .status()
        .expect("exec group-by missing file")
        .success());
    assert!(!Command::new(bin)
        .args(["group-by"])
        .status()
        .expect("exec group-by missing arg")
        .success());
}

#[test]
fn test_cli_tail_latency_e2e_json_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_tail_json");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("tail.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"fast","stage":"s","start_us":0,"duration_us":100},{"name":"slow","stage":"s","start_us":100,"duration_us":9000}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["tail-latency", trace.to_str().unwrap(), "--json"])
        .output()
        .expect("exec tail-latency");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("slow"));
}

#[test]
fn test_cli_tail_latency_e2e_limit() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_tail_limit");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("tail_limit.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"fast","stage":"s","start_us":0,"duration_us":100},{"name":"mid","stage":"s","start_us":100,"duration_us":1000},{"name":"slow","stage":"s","start_us":1100,"duration_us":9000}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["tail-latency", trace.to_str().unwrap(), "--limit", "1", "--json"])
        .output()
        .expect("exec tail-latency limit");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("slow") && !stdout.contains("fast"));
}

#[test]
fn test_cli_tail_latency_e2e_text_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_tail_text");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("tail_text.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"tail_op","stage":"s","start_us":0,"duration_us":5000}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["tail-latency", trace.to_str().unwrap()])
        .output()
        .expect("exec tail-latency text");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("tail_op"));
}

#[test]
fn test_cli_tail_latency_e2e_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    assert!(!Command::new(bin)
        .args(["tail-latency", "/nonexistent/trace_tail.json"])
        .status()
        .expect("exec tail-latency missing file")
        .success());
    assert!(!Command::new(bin)
        .args(["tail-latency"])
        .status()
        .expect("exec tail-latency missing arg")
        .success());
}

#[test]
fn test_cli_throughput_e2e_json_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_tp_json");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("tp.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":1000},{"name":"b","stage":"s","start_us":1000,"duration_us":1000}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["throughput", trace.to_str().unwrap(), "--json"])
        .output()
        .expect("exec throughput");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("ops_per_sec") || stdout.contains("total_spans"));
}

#[test]
fn test_cli_throughput_e2e_threshold_pass_and_fail() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_tp_thresh");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("tp_thresh.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":10000}]}"#,
    )
    .unwrap();

    assert!(Command::new(bin)
        .args(["throughput", trace.to_str().unwrap(), "--min-ops-sec", "10", "--json"])
        .status()
        .expect("exec throughput pass")
        .success());
    assert!(!Command::new(bin)
        .args(["throughput", trace.to_str().unwrap(), "--min-ops-sec", "1000000", "--json"])
        .status()
        .expect("exec throughput fail")
        .success());
}

#[test]
fn test_cli_throughput_e2e_text_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_tp_text");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("tp_text.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":1000}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["throughput", trace.to_str().unwrap()])
        .output()
        .expect("exec throughput text");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.trim().is_empty());
}

#[test]
fn test_cli_throughput_e2e_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    assert!(!Command::new(bin)
        .args(["throughput", "/nonexistent/trace_tp.json"])
        .status()
        .expect("exec throughput missing file")
        .success());
    assert!(!Command::new(bin)
        .args(["throughput"])
        .status()
        .expect("exec throughput missing arg")
        .success());
}

#[test]
fn test_cli_timeline_e2e_json_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_tl_json");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("tl.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"stage1","stage":"s","start_us":0,"duration_us":1000},{"name":"stage2","stage":"s","start_us":1000,"duration_us":2000}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["timeline", trace.to_str().unwrap(), "--json"])
        .output()
        .expect("exec timeline");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.trim().is_empty());
}

#[test]
fn test_cli_timeline_e2e_text_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_tl_text");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("tl_text.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"render","stage":"s","start_us":0,"duration_us":1500}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["timeline", trace.to_str().unwrap()])
        .output()
        .expect("exec timeline text");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.trim().is_empty());
}

#[test]
fn test_cli_timeline_e2e_empty_trace() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_tl_empty");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("tl_empty.json");
    fs::write(&trace, r#"{"spans":[]}"#).unwrap();

    let out = Command::new(bin)
        .args(["timeline", trace.to_str().unwrap(), "--json"])
        .output()
        .expect("exec timeline empty");
    assert!(!out.status.success());
}

#[test]
fn test_cli_timeline_e2e_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    assert!(!Command::new(bin)
        .args(["timeline", "/nonexistent/trace_tl.json"])
        .status()
        .expect("exec timeline missing file")
        .success());
    assert!(!Command::new(bin)
        .args(["timeline"])
        .status()
        .expect("exec timeline missing arg")
        .success());
}

#[test]
fn test_cli_top_e2e_json_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_top_json");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("top.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"small","stage":"s","start_us":0,"duration_us":100},{"name":"big","stage":"s","start_us":100,"duration_us":5000}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["top", trace.to_str().unwrap(), "--json"])
        .output()
        .expect("exec top");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("big"));
}

#[test]
fn test_cli_top_e2e_limit() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_top_limit");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("top_limit.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"small","stage":"s","start_us":0,"duration_us":100},{"name":"big","stage":"s","start_us":100,"duration_us":5000}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["top", trace.to_str().unwrap(), "--limit", "1", "--json"])
        .output()
        .expect("exec top limit");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("big") && !stdout.contains("small"));
}

#[test]
fn test_cli_top_e2e_text_output() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    let tmp = std::env::temp_dir().join("inferprobe_top_text");
    let _ = fs::create_dir_all(&tmp);
    let trace = tmp.join("top_text.json");
    fs::write(
        &trace,
        r#"{"spans":[{"name":"top_op","stage":"s","start_us":0,"duration_us":2500}]}"#,
    )
    .unwrap();

    let out = Command::new(bin)
        .args(["top", trace.to_str().unwrap()])
        .output()
        .expect("exec top text");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("top_op"));
}

#[test]
fn test_cli_top_e2e_error_handling() {
    let bin = env!("CARGO_BIN_EXE_inferprobe");
    assert!(!Command::new(bin)
        .args(["top", "/nonexistent/trace_top.json"])
        .status()
        .expect("exec top missing file")
        .success());
    assert!(!Command::new(bin)
        .args(["top"])
        .status()
        .expect("exec top missing arg")
        .success());
}
