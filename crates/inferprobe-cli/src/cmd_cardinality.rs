//! Span-name cardinality analysis and gate subcommand runner.

use inferprobe_core::analyze_cardinality;

use crate::args::parse_cardinality::CardinalityArgs;
use crate::cmd_check_trace::finish_gate;
use crate::cmd_diff_traces::{fail, load_trace};

/// Evaluates trace span-name cardinality and exits non-zero on error or ceiling breach.
pub fn exec_cardinality(opts: &CardinalityArgs) {
    let session = load_trace(&opts.trace_file, "input");
    let report = analyze_cardinality(session.spans(), opts.max_unique, opts.limit)
        .unwrap_or_else(|e| fail(format!("cardinality error '{}': {e}", opts.trace_file)));
    finish_gate(
        report.passed,
        opts.json,
        &report.to_json(),
        &report.to_text(),
    );
}
