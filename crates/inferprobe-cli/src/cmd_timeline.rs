//! Timeline and concurrency analysis subcommand execution.

use std::{fs, process};

use inferprobe_core::{analyze_timeline, parse_trace_json_or_ndjson};

use crate::args::parse_timeline::TimelineArgs;

/// Computes and prints a timeline concurrency report for `opts.trace_file`.
pub fn exec_timeline(opts: &TimelineArgs) {
    let report = fs::read_to_string(&opts.trace_file)
        .map_err(|e| format!("failed to read '{}': {e}", opts.trace_file))
        .and_then(|raw| {
            parse_trace_json_or_ndjson(&raw)
                .map_err(|e| format!("invalid trace '{}': {e}", opts.trace_file))
        })
        .and_then(|s| analyze_timeline(s.spans()))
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
