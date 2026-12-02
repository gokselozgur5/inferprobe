//! Forbidden span-name policy gate subcommand runner.

use inferprobe_core::check_forbidden_names;

use crate::args::parse_check_names::CheckNamesArgs;
use crate::cmd_check_trace::finish_gate;
use crate::cmd_diff_traces::{fail, load_trace};

/// Evaluates trace span names against forbidden patterns and exits 1 on violation.
pub fn exec_check_names(opts: &CheckNamesArgs) {
    let session = load_trace(&opts.trace_file, "input");
    let report = check_forbidden_names(session.spans(), &opts.patterns)
        .unwrap_or_else(|e| fail(format!("check-names error '{}': {e}", opts.trace_file)));
    finish_gate(
        report.passed,
        opts.json,
        &report.to_json(),
        &report.to_text(),
    );
}
