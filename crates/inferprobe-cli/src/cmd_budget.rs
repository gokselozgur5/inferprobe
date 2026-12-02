//! Budget SLA gate subcommand runner.

use std::fs;
use std::process;

use inferprobe_core::{evaluate_budget, parse_bench_report};

use crate::args::parse_budget::BudgetArgs;

/// Evaluates a report against `opts.policy` and exits non-zero on failure.
pub fn exec_budget(opts: &BudgetArgs) {
    let raw = fs::read_to_string(&opts.report_file).unwrap_or_else(|e| {
        eprintln!("Error: failed to read '{}': {}", opts.report_file, e);
        process::exit(1);
    });
    let metrics = parse_bench_report(&raw).unwrap_or_else(|e| {
        eprintln!("Error: report '{}' invalid: {}", opts.report_file, e);
        process::exit(1);
    });
    let report = evaluate_budget(&metrics, &opts.policy).unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        process::exit(1);
    });
    if opts.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
    }
    if !report.passed {
        process::exit(1);
    }
}
