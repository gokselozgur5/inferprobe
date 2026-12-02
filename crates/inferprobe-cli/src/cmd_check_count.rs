//! Span-count bounds gate subcommand runner.

use inferprobe_core::check_span_count;

use crate::args::parse_check_count::CheckCountArgs;
use crate::cmd_check_trace::finish_gate;
use crate::cmd_diff_traces::{fail, load_trace};

/// Checks trace span count against `opts.min_count` and `opts.max_count`, exiting 1 on breach.
pub fn exec_check_count(opts: &CheckCountArgs) {
    let session = load_trace(&opts.trace_file, "input");
    let rep = check_span_count(session.spans(), opts.min_count, opts.max_count)
        .unwrap_or_else(|e| fail(format!("check-count error '{}': {e}", opts.trace_file)));
    finish_gate(rep.passed, opts.json, &rep.to_json(), &rep.to_text());
}
