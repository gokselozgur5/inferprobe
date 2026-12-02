//! Idle-gap analysis subcommand runner.

use std::fs;

use inferprobe_core::{find_idle_gaps, parse_trace_json_or_ndjson};

use crate::args::parse_gaps::GapsArgs;
use crate::cmd_diff_traces::fail;

/// Finds idle gaps in `opts.trace_file` and prints JSON or text output.
pub fn exec_gaps(opts: &GapsArgs) {
    let raw = fs::read_to_string(&opts.trace_file)
        .unwrap_or_else(|e| fail(format!("failed to read '{}': {e}", opts.trace_file)));
    let session = parse_trace_json_or_ndjson(&raw)
        .unwrap_or_else(|e| fail(format!("invalid trace '{}': {e}", opts.trace_file)));
    let report = find_idle_gaps(session.spans(), opts.min_gap_ms, opts.limit)
        .unwrap_or_else(|e| fail(format!("gaps error '{}': {e}", opts.trace_file)));
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
    }
}
