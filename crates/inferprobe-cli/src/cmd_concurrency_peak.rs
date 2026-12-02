//! Peak concurrency analysis and gate subcommand runner.

use std::fs;

use inferprobe_core::{analyze_concurrency_peak, parse_trace_json_or_ndjson};

use crate::args::parse_concurrency_peak::ConcurrencyPeakArgs;
use crate::cmd_check_trace::finish_gate;
use crate::cmd_diff_traces::fail;

/// Evaluates trace peak concurrency and exits non-zero on error or limit breach.
pub fn exec_concurrency_peak(opts: &ConcurrencyPeakArgs) {
    let raw = fs::read_to_string(&opts.trace_file)
        .unwrap_or_else(|e| fail(format!("failed to read '{}': {e}", opts.trace_file)));
    let session = parse_trace_json_or_ndjson(&raw)
        .unwrap_or_else(|e| fail(format!("invalid trace '{}': {e}", opts.trace_file)));
    let report = analyze_concurrency_peak(session.spans(), opts.max_concurrent)
        .unwrap_or_else(|e| fail(format!("concurrency-peak error '{}': {e}", opts.trace_file)));
    finish_gate(
        report.passed,
        opts.json,
        &report.to_json(),
        &report.to_text(),
    );
}
