//! Memory growth and peak RSS gate subcommand runner.

use std::fs;

use inferprobe_core::{analyze_memory_growth, parse_trace_json_or_ndjson};

use crate::args::parse_check_memory::CheckMemoryArgs;
use crate::cmd_check_trace::finish_gate;
use crate::cmd_diff_traces::fail;

/// Evaluates trace memory usage against peak/growth thresholds and exits non-zero on failure.
pub fn exec_check_memory(opts: &CheckMemoryArgs) {
    let raw = fs::read_to_string(&opts.trace_file)
        .unwrap_or_else(|e| fail(format!("failed to read '{}': {e}", opts.trace_file)));
    let session = parse_trace_json_or_ndjson(&raw)
        .unwrap_or_else(|e| fail(format!("invalid trace '{}': {e}", opts.trace_file)));
    let report = analyze_memory_growth(session.spans(), opts.max_rss_kb, opts.max_growth_kb)
        .unwrap_or_else(|e| fail(format!("check-memory error '{}': {e}", opts.trace_file)));
    finish_gate(
        report.passed,
        opts.json,
        &report.to_json(),
        &report.to_text(),
    );
}
