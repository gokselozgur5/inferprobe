//! Monotonic timestamp order gate subcommand runner.

use inferprobe_core::check_monotonic_order;

use crate::args::parse_check_order::CheckOrderArgs;
use crate::cmd_check_trace::finish_gate;
use crate::cmd_diff_traces::{fail, load_trace};

/// Checks trace spans for monotonic `start_us` order and exits 1 on violation.
pub fn exec_check_order(opts: &CheckOrderArgs) {
    let session = load_trace(&opts.trace_file, "input");
    let report = check_monotonic_order(session.spans())
        .unwrap_or_else(|e| fail(format!("check-order error '{}': {e}", opts.trace_file)));
    finish_gate(
        report.passed,
        opts.json,
        &report.to_json(),
        &report.to_text(),
    );
}
