//! Trace schema validation subcommand execution.

use std::{fs, process};

use inferprobe_core::validate_trace;

use crate::args::parse_validate::ValidateArgs;

/// Validates `opts.trace_file` and exits non-zero when unreadable or invalid.
pub fn exec_validate(opts: &ValidateArgs) {
    let raw = fs::read_to_string(&opts.trace_file).unwrap_or_else(|e| {
        eprintln!("Error: failed to read '{}': {e}", opts.trace_file);
        process::exit(1);
    });
    let report = validate_trace(&raw);
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
    }
    if !report.valid {
        process::exit(1);
    }
}
