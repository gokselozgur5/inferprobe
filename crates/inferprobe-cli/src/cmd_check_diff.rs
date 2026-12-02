//! Trace-diff regression gate subcommand execution.

use inferprobe_core::check_diff_regressions;

use crate::args::parse_check_diff::CheckDiffArgs;
use crate::cmd_check_trace::finish_gate;
use crate::cmd_diff_traces::{fail, load_trace};

/// Gates per-span-name latency regressions between baseline and candidate trace files.
pub fn exec_check_diff(opts: &CheckDiffArgs) {
    let base = load_trace(&opts.baseline_file, "baseline");
    let cand = load_trace(&opts.candidate_file, "candidate");
    let rep = check_diff_regressions(base.spans(), cand.spans(), opts.max_regression_pct)
        .unwrap_or_else(|e| fail(format!("check-diff error: {e}")));
    finish_gate(rep.passed, opts.json, &rep.to_json(), &rep.to_text());
}
