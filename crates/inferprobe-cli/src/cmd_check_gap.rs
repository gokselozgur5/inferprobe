//! Idle-gap threshold gate subcommand runner.

use inferprobe_core::check_max_idle_gap;

use crate::args::parse_check_gap::CheckGapArgs;
use crate::cmd_check_trace::finish_gate;
use crate::cmd_diff_traces::{fail, load_trace};

/// Checks trace idle gaps against `opts.max_gap_ms` and exits 1 on breach.
pub fn exec_check_gap(opts: &CheckGapArgs) {
    let session = load_trace(&opts.trace_file, "input");
    let rep = check_max_idle_gap(session.spans(), opts.max_gap_ms)
        .unwrap_or_else(|e| fail(format!("check-gap error '{}': {e}", opts.trace_file)));
    finish_gate(rep.passed, opts.json, &rep.to_json(), &rep.to_text());
}
