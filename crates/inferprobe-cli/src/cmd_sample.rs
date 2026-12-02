//! Trace downsampling subcommand runner.

use std::fs;

use inferprobe_core::{format_sampled_spans_json, sample_spans};

use crate::args::parse_sample::SampleArgs;
use crate::cmd_diff_traces::{fail, load_trace};

/// Samples every Nth span from an input trace and optionally writes `--out`.
pub fn exec_sample(opts: &SampleArgs) {
    let session = load_trace(&opts.trace_file, "input");
    let report = sample_spans(session.spans(), opts.every)
        .unwrap_or_else(|e| fail(format!("sample error '{}': {e}", opts.trace_file)));
    if let Some(out_path) = &opts.out_file {
        fs::write(out_path, format_sampled_spans_json(&report.spans))
            .unwrap_or_else(|e| fail(format!("failed to write '{out_path}': {e}")));
    }
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
        if let Some(out_path) = &opts.out_file {
            println!("Sampled trace saved to {out_path}");
        }
    }
}
