//! Per-span latency histogram subcommand runner.

use inferprobe_core::span_histogram;

use crate::args::parse_span_histogram::SpanHistogramArgs;
use crate::cmd_diff_traces::{fail, load_trace};

/// Computes latency percentiles and ASCII histogram for one span name in `opts.trace_file`.
pub fn exec_span_histogram(opts: &SpanHistogramArgs) {
    let session = load_trace(&opts.trace_file, "input");
    let report = span_histogram(session.spans(), &opts.name, opts.bins)
        .unwrap_or_else(|e| fail(format!("span-histogram error '{}': {e}", opts.trace_file)));
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
    }
}
