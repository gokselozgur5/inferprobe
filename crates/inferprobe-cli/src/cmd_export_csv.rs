//! CSV trace exporter subcommand execution.

use std::fs;
use std::process;

use inferprobe_core::{parse_trace_json_or_ndjson, spans_to_csv, Span};

use crate::args::parse_export_csv::ExportCsvArgs;

fn fail(msg: String) -> ! {
    eprintln!("Error: {msg}");
    process::exit(1);
}

pub(crate) fn run_span_export(
    trace_file: &str,
    out_file: Option<&str>,
    cmd: &str,
    render: fn(&[Span]) -> Result<String, String>,
) {
    let raw = fs::read_to_string(trace_file)
        .unwrap_or_else(|e| fail(format!("failed to read '{trace_file}': {e}")));
    let session = parse_trace_json_or_ndjson(&raw)
        .unwrap_or_else(|e| fail(format!("invalid trace '{trace_file}': {e}")));
    let output = render(session.spans())
        .unwrap_or_else(|e| fail(format!("{cmd} error '{trace_file}': {e}")));
    if let Some(out_path) = out_file {
        fs::write(out_path, &output)
            .unwrap_or_else(|e| fail(format!("failed to write '{out_path}': {e}")));
        println!("Exported {} spans to {out_path}", session.len());
    } else {
        print!("{output}");
    }
}

/// Exports spans from `opts.trace_file` as RFC 4180 CSV to `--out` or stdout.
pub fn exec_export_csv(opts: &ExportCsvArgs) {
    run_span_export(
        &opts.trace_file,
        opts.out_file.as_deref(),
        "export-csv",
        spans_to_csv,
    );
}
