//! Trace filtering subcommand runner.

use std::fs;
use std::process;

use inferprobe_core::{
    filter_traces, format_filtered_spans_json, parse_trace_json_or_ndjson, FilterPolicy,
};

use crate::args::parse_filter_trace::FilterTraceArgs;

fn fail(msg: String) -> ! {
    eprintln!("Error: {msg}");
    process::exit(1);
}

/// Filters spans from an input trace, prints report/JSON, and optionally writes `--out`.
pub fn exec_filter_trace(opts: &FilterTraceArgs) {
    let raw = fs::read_to_string(&opts.trace_file)
        .unwrap_or_else(|e| fail(format!("failed to read '{}': {e}", opts.trace_file)));
    let session = parse_trace_json_or_ndjson(&raw)
        .unwrap_or_else(|e| fail(format!("invalid trace '{}': {e}", opts.trace_file)));
    let policy = FilterPolicy {
        min_duration_ms: opts.min_duration_ms,
        name_contains: opts.name_contains.clone(),
    };
    let report = filter_traces(session.spans(), &policy)
        .unwrap_or_else(|e| fail(format!("filter-trace error '{}': {e}", opts.trace_file)));
    if let Some(out_path) = &opts.out_file {
        fs::write(out_path, format_filtered_spans_json(&report.spans))
            .unwrap_or_else(|e| fail(format!("failed to write '{out_path}': {e}")));
    }
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
        if let Some(out_path) = &opts.out_file {
            println!("Filtered trace saved to {out_path}");
        }
    }
}
