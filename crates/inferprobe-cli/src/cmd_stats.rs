//! Stats subcommand execution.

use std::fs;
use std::process;

use inferprobe_core::{compute_latency_stats, parse_latency_samples};

fn fail(msg: String) -> ! {
    eprintln!("Error: {msg}");
    process::exit(1);
}

/// Computes latency distribution percentiles and ASCII histogram for `input_path`.
pub fn exec_stats(input_path: &str, json: bool) {
    let raw = fs::read_to_string(input_path)
        .unwrap_or_else(|e| fail(format!("failed to read '{input_path}': {e}")));
    let samples = parse_latency_samples(&raw)
        .unwrap_or_else(|e| fail(format!("invalid input '{input_path}': {e}")));
    let stats = compute_latency_stats(&samples)
        .unwrap_or_else(|e| fail(format!("stats error '{input_path}': {e}")));
    if json {
        println!("{}", stats.to_json());
    } else {
        print!("{}", stats.to_text());
    }
}
