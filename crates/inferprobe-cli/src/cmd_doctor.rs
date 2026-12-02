//! Doctor subcommand implementation.

use std::process;

use inferprobe_core::collect_doctor_report;

/// Executes `inferprobe doctor [--json]` and exits non-zero on check failure.
pub fn exec_doctor(json: bool) {
    let report = collect_doctor_report();
    if json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
    }
    if !report.passed {
        process::exit(1);
    }
}
