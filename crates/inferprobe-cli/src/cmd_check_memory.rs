//! Memory growth and peak RSS gate subcommand runner.

use std::fs;
use std::process;

use inferprobe_core::{analyze_memory_growth, parse_trace_json_or_ndjson};

use crate::args::parse_check_memory::CheckMemoryArgs;

fn fail(msg: String) -> ! {
    eprintln!("Error: {msg}");
    process::exit(1);
}

/// Evaluates trace memory usage against peak/growth thresholds and exits non-zero on failure.
pub fn exec_check_memory(opts: &CheckMemoryArgs) {
    let raw = fs::read_to_string(&opts.trace_file)
        .unwrap_or_else(|e| fail(format!("failed to read '{}': {e}", opts.trace_file)));
    let session = parse_trace_json_or_ndjson(&raw)
        .unwrap_or_else(|e| fail(format!("invalid trace '{}': {e}", opts.trace_file)));
    let report = analyze_memory_growth(session.spans(), opts.max_rss_kb, opts.max_growth_kb)
        .unwrap_or_else(|e| fail(format!("check-memory error '{}': {e}", opts.trace_file)));
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
    }
    if !report.passed {
        process::exit(1);
    }
}
