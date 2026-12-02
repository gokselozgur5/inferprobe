//! Compare subcommand logic.

use std::fs;
use std::process;

use inferprobe_core::{compare_reports, parse_bench_report, ComparePolicy, CompareReport};

/// Legacy entry point kept until strict compare flag parsing lands.
pub fn exec_compare(base_p: &str, curr_p: &str, p99_th: Option<f64>, mean_th: Option<f64>) {
    let policy = if p99_th.is_none() && mean_th.is_none() {
        ComparePolicy::default()
    } else {
        ComparePolicy {
            max_regression_pct: None,
            max_p99_pct: Some(p99_th.unwrap_or(10.0)),
            max_mean_pct: Some(mean_th.unwrap_or(5.0)),
        }
    };
    exec_compare_with_policy(base_p, curr_p, &policy, false);
}

/// Evaluates baseline vs candidate reports under `policy` and prints text or JSON.
pub fn exec_compare_with_policy(base_p: &str, cand_p: &str, policy: &ComparePolicy, json: bool) {
    let b_str = read_report_file(base_p, "baseline");
    let c_str = read_report_file(cand_p, "candidate");
    let base = parse_bench_report(&b_str).unwrap_or_else(|e| {
        eprintln!("Error: baseline '{}' invalid: {}", base_p, e);
        process::exit(1);
    });
    let cand = parse_bench_report(&c_str).unwrap_or_else(|e| {
        eprintln!("Error: candidate '{}' invalid: {}", cand_p, e);
        process::exit(1);
    });
    let rep = compare_reports(&base, &cand, policy);
    if json {
        println!("{}", rep.to_json());
    } else {
        print_text_summary(&rep);
    }
    if !rep.passed {
        eprintln!("FAILED: Regression gate violated: {:?}", rep.violations);
        process::exit(1);
    }
}

fn read_report_file(path: &str, label: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("Error: failed to read {} '{}': {}", label, path, e);
        process::exit(1);
    })
}

fn print_text_summary(rep: &CompareReport) {
    println!(
        "p50: {:.3}ms -> {:.3}ms ({:+.2}%) | p95: {:.3}ms -> {:.3}ms ({:+.2}%) | p99: {:.3}ms -> {:.3}ms ({:+.2}%)",
        rep.p50_baseline_ms, rep.p50_candidate_ms, rep.p50_delta_pct,
        rep.p95_baseline_ms, rep.p95_candidate_ms, rep.p95_delta_pct,
        rep.p99_baseline_ms, rep.p99_candidate_ms, rep.p99_delta_pct,
    );
    if let Some(limit) = rep.max_regression_pct {
        println!("max_regression_pct: +{:.2}%", limit);
    }
    if rep.passed {
        println!("PASSED: No regression detected.");
    }
}

pub fn parse_key(json: &str, key: &str) -> Option<f64> {
    let needle = format!("\"{}\":", key);
    let pos = json.find(&needle)?;
    let rem = json[pos + needle.len()..].trim_start();
    let num: String = rem
        .chars()
        .take_while(|c| {
            c.is_ascii_digit() || *c == '.' || *c == '-' || *c == '+' || *c == 'e' || *c == 'E'
        })
        .collect();
    num.parse::<f64>().ok().filter(|v| v.is_finite())
}
