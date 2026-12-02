//! Execution trace deterministic timestamp sorting subcommand runner.

use std::fs;

use inferprobe_core::{format_sorted_spans_json, sort_spans};

use crate::args::parse_sort_trace::SortTraceArgs;
use crate::cmd_diff_traces::{fail, load_trace};

/// Sorts spans deterministically by `(start_us, duration_us, name)` and optionally writes `--out`.
pub fn exec_sort_trace(opts: &SortTraceArgs) {
    let session = load_trace(&opts.trace_file, "input");
    let report = sort_spans(session.spans())
        .unwrap_or_else(|e| fail(format!("sort-trace error '{}': {e}", opts.trace_file)));
    if let Some(out_path) = &opts.out_file {
        fs::write(out_path, format_sorted_spans_json(&report.spans))
            .unwrap_or_else(|e| fail(format!("failed to write '{out_path}': {e}")));
    }
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
        if let Some(out_path) = &opts.out_file {
            println!("Sorted trace saved to {out_path}");
        }
    }
}
