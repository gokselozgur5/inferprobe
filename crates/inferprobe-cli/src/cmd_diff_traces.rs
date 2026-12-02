//! Trace-diff subcommand execution.

use std::fs;
use std::process;

use inferprobe_core::{diff_traces, parse_trace_json_or_ndjson, TraceSession};

use crate::args::parse_diff_traces::DiffTracesArgs;

pub(crate) fn fail(msg: String) -> ! {
    eprintln!("Error: {msg}");
    process::exit(1);
}

pub(crate) fn load_trace(path: &str, label: &str) -> TraceSession {
    let raw = fs::read_to_string(path)
        .unwrap_or_else(|e| fail(format!("failed to read {label} '{path}': {e}")));
    parse_trace_json_or_ndjson(&raw)
        .unwrap_or_else(|e| fail(format!("invalid {label} trace '{path}': {e}")))
}

/// Diffs per-span total durations between baseline and candidate trace files.
pub fn exec_diff_traces(opts: &DiffTracesArgs) {
    let base = load_trace(&opts.baseline_file, "baseline");
    let cand = load_trace(&opts.candidate_file, "candidate");
    let report = diff_traces(base.spans(), cand.spans(), opts.limit)
        .unwrap_or_else(|e| fail(format!("diff-traces error: {e}")));
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
    }
}
