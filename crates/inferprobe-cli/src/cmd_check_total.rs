//! Total-duration threshold gate subcommand runner.

use inferprobe_core::check_total_duration;

use crate::args::parse_check_total::CheckTotalArgs;
use crate::cmd_check_trace::finish_gate;
use crate::cmd_diff_traces::{fail, load_trace};

/// Checks cumulative trace duration against `opts.max_total_ms` and exits 1 on breach.
pub fn exec_check_total(opts: &CheckTotalArgs) {
    let session = load_trace(&opts.trace_file, "input");
    let rep = check_total_duration(session.spans(), opts.max_total_ms)
        .unwrap_or_else(|e| fail(format!("check-total error '{}': {e}", opts.trace_file)));
    finish_gate(rep.passed, opts.json, &rep.to_json(), &rep.to_text());
}
