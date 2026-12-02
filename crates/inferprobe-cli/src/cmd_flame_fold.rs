//! Folded-stack flamegraph exporter subcommand execution.

use inferprobe_core::spans_to_folded;

use crate::args::parse_flame_fold::FlameFoldArgs;
use crate::cmd_export_csv::run_span_export;

/// Exports spans from `opts.trace_file` as folded stacks to `--out` or stdout.
pub fn exec_flame_fold(opts: &FlameFoldArgs) {
    run_span_export(
        &opts.trace_file,
        opts.out_file.as_deref(),
        "flame-fold",
        spans_to_folded,
    );
}
