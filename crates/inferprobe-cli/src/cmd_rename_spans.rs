//! Span prefix normalization subcommand runner.

use std::fs;

use inferprobe_core::{format_renamed_spans_json, rename_span_prefixes};

use crate::args::parse_rename_spans::RenameSpansArgs;
use crate::cmd_diff_traces::{fail, load_trace};

/// Rewrites matching span name prefixes and optionally writes `--out`.
pub fn exec_rename_spans(opts: &RenameSpansArgs) {
    let session = load_trace(&opts.trace_file, "input");
    let report = rename_span_prefixes(session.spans(), &opts.from_prefix, &opts.to_prefix)
        .unwrap_or_else(|e| fail(format!("rename-spans error '{}': {e}", opts.trace_file)));
    if let Some(out_path) = &opts.out_file {
        fs::write(out_path, format_renamed_spans_json(&report.spans))
            .unwrap_or_else(|e| fail(format!("failed to write '{out_path}': {e}")));
    }
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
        if let Some(out_path) = &opts.out_file {
            println!("Renamed trace saved to {out_path}");
        }
    }
}
