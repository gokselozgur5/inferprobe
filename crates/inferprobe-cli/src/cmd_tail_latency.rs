//! Per-span tail latency percentile subcommand execution.

use std::{fs, process};

use inferprobe_core::{parse_trace_json_or_ndjson, tail_latency_by_name};

use crate::args::parse_tail_latency::TailLatencyArgs;

fn fail(msg: String) -> ! {
    eprintln!("Error: {msg}");
    process::exit(1);
}

/// Computes per-span percentiles in `opts.trace_file` and prints text or JSON output.
pub fn exec_tail_latency(opts: &TailLatencyArgs) {
    let raw = fs::read_to_string(&opts.trace_file)
        .unwrap_or_else(|e| fail(format!("failed to read '{}': {e}", opts.trace_file)));
    let session = parse_trace_json_or_ndjson(&raw)
        .unwrap_or_else(|e| fail(format!("invalid trace '{}': {e}", opts.trace_file)));
    let report = tail_latency_by_name(session.spans(), opts.limit)
        .unwrap_or_else(|e| fail(format!("tail-latency error '{}': {e}", opts.trace_file)));
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
    }
}
