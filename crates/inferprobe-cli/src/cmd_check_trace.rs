//! Trace outlier gate subcommand runner.

use std::fs;
use std::process;

use inferprobe_core::{check_trace_outliers, parse_trace_json_or_ndjson};

use crate::args::parse_check_trace::CheckTraceArgs;

fn fail(msg: String) -> ! {
    eprintln!("Error: {msg}");
    process::exit(1);
}

pub(crate) fn finish_gate(passed: bool, json: bool, json_str: &str, text_str: &str) {
    if json {
        println!("{json_str}");
    } else {
        print!("{text_str}");
    }
    if !passed {
        process::exit(1);
    }
}

/// Evaluates trace spans against latency/RSS thresholds and exits non-zero on failure.
pub fn exec_check_trace(opts: &CheckTraceArgs) {
    let raw = fs::read_to_string(&opts.trace_file)
        .unwrap_or_else(|e| fail(format!("failed to read '{}': {e}", opts.trace_file)));
    let session = parse_trace_json_or_ndjson(&raw)
        .unwrap_or_else(|e| fail(format!("invalid trace '{}': {e}", opts.trace_file)));
    let report = check_trace_outliers(session.spans(), opts.max_span_ms, opts.max_rss_mb)
        .unwrap_or_else(|e| fail(format!("check-trace error '{}': {e}", opts.trace_file)));
    finish_gate(
        report.passed,
        opts.json,
        &report.to_json(),
        &report.to_text(),
    );
}
