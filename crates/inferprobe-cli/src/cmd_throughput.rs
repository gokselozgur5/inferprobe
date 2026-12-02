//! Throughput analysis and gate subcommand runner.

use inferprobe_core::analyze_throughput;

use crate::args::parse_throughput::ThroughputArgs;
use crate::cmd_check_trace::finish_gate;
use crate::cmd_diff_traces::{fail, load_trace};

/// Evaluates trace throughput and exits non-zero on error or floor breach.
pub fn exec_throughput(opts: &ThroughputArgs) {
    let session = load_trace(&opts.trace_file, "input");
    let report = analyze_throughput(session.spans(), opts.min_ops_per_sec)
        .unwrap_or_else(|e| fail(format!("throughput error '{}': {e}", opts.trace_file)));
    finish_gate(
        report.passed,
        opts.json,
        &report.to_json(),
        &report.to_text(),
    );
}
