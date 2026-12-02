//! Per-span-name aggregation subcommand execution.

use std::fs;
use std::process;

use inferprobe_core::{group_spans, parse_trace_json_or_ndjson};

use crate::args::parse_group_by::GroupByArgs;

fn fail(msg: String) -> ! {
    eprintln!("Error: {msg}");
    process::exit(1);
}

/// Aggregates span statistics in `opts.trace_file` and prints text or JSON output.
pub fn exec_group_by(opts: &GroupByArgs) {
    let raw = fs::read_to_string(&opts.trace_file)
        .unwrap_or_else(|e| fail(format!("failed to read '{}': {e}", opts.trace_file)));
    let session = parse_trace_json_or_ndjson(&raw)
        .unwrap_or_else(|e| fail(format!("invalid trace '{}': {e}", opts.trace_file)));
    let report = group_spans(session.spans(), opts.sort_by, opts.limit)
        .unwrap_or_else(|e| fail(format!("group-by error '{}': {e}", opts.trace_file)));
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
    }
}
