use super::*;

fn sample_metrics(rss_kb: Option<u64>) -> BenchReportMetrics {
    BenchReportMetrics {
        p50_ms: 2.5,
        p95_ms: 5.0,
        p99_ms: 9.0,
        mean_ms: Some(3.0),
        rss_kb,
    }
}

#[test]
fn test_evaluate_budget_pass_boundary_and_partial_policy() {
    let m = sample_metrics(Some(32 * 1024));
    let exact = BudgetPolicy {
        max_p50_ms: Some(2.5),
        max_p95_ms: Some(5.0),
        max_p99_ms: Some(9.0),
        max_rss_mb: Some(32.0),
    };
    let rep = evaluate_budget(&m, &exact).expect("exact bounds pass");
    assert!(rep.passed && rep.checks.len() == 4 && rep.checks.iter().all(|c| c.passed));

    let single = BudgetPolicy {
        max_p99_ms: Some(10.0),
        ..BudgetPolicy::default()
    };
    let rep_one = evaluate_budget(&m, &single).expect("single check passes");
    assert!(rep_one.passed && rep_one.checks.len() == 1);
}

#[test]
fn test_evaluate_budget_breach_missing_rss_and_validation() {
    let m = sample_metrics(None);
    let breach = BudgetPolicy {
        max_p50_ms: Some(2.0),
        max_p95_ms: Some(6.0),
        max_p99_ms: Some(8.0),
        max_rss_mb: Some(64.0),
    };
    let rep = evaluate_budget(&m, &breach).expect("evaluates checks");
    assert!(!rep.passed && rep.checks.len() == 4);
    assert!(!rep.checks[0].passed && rep.checks[1].passed && !rep.checks[2].passed);
    assert!(!rep.checks[3].passed && rep.checks[3].actual.is_none());

    assert!(evaluate_budget(&m, &BudgetPolicy::default()).is_err());
    let neg = BudgetPolicy {
        max_p99_ms: Some(-1.0),
        ..BudgetPolicy::default()
    };
    assert!(evaluate_budget(&m, &neg).is_err());
    let nan = BudgetPolicy {
        max_rss_mb: Some(f64::NAN),
        ..BudgetPolicy::default()
    };
    assert!(evaluate_budget(&m, &nan).is_err());
}

#[test]
fn test_budget_report_json_and_text_formatting() {
    let m = sample_metrics(Some(64 * 1024));
    let policy = BudgetPolicy {
        max_p99_ms: Some(10.0),
        max_rss_mb: Some(32.0),
        ..BudgetPolicy::default()
    };
    let rep = evaluate_budget(&m, &policy).expect("evaluates");
    assert!(!rep.passed);

    let json = rep.to_json();
    assert!(json.contains("\"passed\":false"));
    assert!(json.contains(
        "\"metric\":\"p99_ms\",\"actual\":9.0000,\"limit\":10.0000,\"unit\":\"ms\",\"passed\":true"
    ));
    assert!(json.contains("\"metric\":\"rss_mb\",\"actual\":64.0000,\"limit\":32.0000,\"unit\":\"MB\",\"passed\":false"));

    let text = rep.to_text();
    assert!(text.contains("[PASS] p99_ms: 9.000ms <= 10.000ms"));
    assert!(text.contains("[FAIL] rss_mb: 64.000MB > 32.000MB"));
    assert!(text.contains("STATUS: FAILED (1/2 checks passed, 1 failed)"));

    let missing_rss = evaluate_budget(&sample_metrics(None), &policy)
        .unwrap()
        .to_json();
    assert!(missing_rss.contains("\"metric\":\"rss_mb\",\"actual\":null"));
}
