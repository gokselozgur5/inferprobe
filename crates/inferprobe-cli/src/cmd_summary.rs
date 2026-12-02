//! Unified trace summary subcommand execution.

use std::{fs, process};

use inferprobe_core::{parse_trace_json_or_ndjson, summarize_trace};

use crate::args::parse_summary::SummaryArgs;

/// Computes and prints a unified trace summary for `opts.trace_file`.
pub fn exec_summary(opts: &SummaryArgs) {
    let report = fs::read_to_string(&opts.trace_file)
        .map_err(|e| format!("failed to read '{}': {e}", opts.trace_file))
        .and_then(|raw| {
            parse_trace_json_or_ndjson(&raw)
                .map_err(|e| format!("invalid trace '{}': {e}", opts.trace_file))
        })
        .and_then(|s| summarize_trace(s.spans()))
        .unwrap_or_else(|msg| {
            eprintln!("Error: {msg}");
            process::exit(1);
        });
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
    }
}
