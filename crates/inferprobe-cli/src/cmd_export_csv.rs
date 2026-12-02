//! CSV trace exporter subcommand execution.

use std::fs;
use std::process;

use inferprobe_core::{parse_trace_json_or_ndjson, spans_to_csv};

use crate::args::parse_export_csv::ExportCsvArgs;

fn fail(msg: String) -> ! {
    eprintln!("Error: {msg}");
    process::exit(1);
}

/// Exports spans from `opts.trace_file` as RFC 4180 CSV to `--out` or stdout.
pub fn exec_export_csv(opts: &ExportCsvArgs) {
    let raw = fs::read_to_string(&opts.trace_file)
        .unwrap_or_else(|e| fail(format!("failed to read '{}': {e}", opts.trace_file)));
    let session = parse_trace_json_or_ndjson(&raw)
        .unwrap_or_else(|e| fail(format!("invalid trace '{}': {e}", opts.trace_file)));
    let csv = spans_to_csv(session.spans())
        .unwrap_or_else(|e| fail(format!("export-csv error '{}': {e}", opts.trace_file)));
    if let Some(out_path) = &opts.out_file {
        fs::write(out_path, &csv)
            .unwrap_or_else(|e| fail(format!("failed to write '{out_path}': {e}")));
        println!("Exported {} spans to {out_path}", session.len());
    } else {
        print!("{csv}");
    }
}
