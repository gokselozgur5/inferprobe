//! Trace time-window slicing subcommand runner.

use std::fs;

use inferprobe_core::{format_sliced_spans_json, slice_trace, SlicePolicy};

use crate::args::parse_slice_trace::SliceTraceArgs;
use crate::cmd_diff_traces::{fail, load_trace};

/// Slices spans from an input trace by `start_us` window and optionally writes `--out`.
pub fn exec_slice_trace(opts: &SliceTraceArgs) {
    let session = load_trace(&opts.trace_file, "input");
    let policy = SlicePolicy {
        start_us: opts.start_us,
        end_us: opts.end_us,
    };
    let report = slice_trace(session.spans(), &policy)
        .unwrap_or_else(|e| fail(format!("slice-trace error '{}': {e}", opts.trace_file)));
    if let Some(out_path) = &opts.out_file {
        fs::write(out_path, format_sliced_spans_json(&report.spans))
            .unwrap_or_else(|e| fail(format!("failed to write '{out_path}': {e}")));
    }
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
        if let Some(out_path) = &opts.out_file {
            println!("Sliced trace saved to {out_path}");
        }
    }
}
