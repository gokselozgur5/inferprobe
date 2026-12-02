use super::*;

fn span(name: &str, duration_us: u64) -> Span {
    Span::new(name, "infer", 0, duration_us, "gpu:0", 0)
}

#[test]
fn test_check_diff_validation_and_matching_gate() {
    let base = vec![
        span("ok", 1_000),
        span("ok", 1_000),
        span("zero", 0),
        span("only_b", 5_000),
    ];
    let cand = vec![
        span("ok", 2_200),
        span("zero", 5_000),
        span("only_c", 9_000),
    ];
    let pass = check_diff_regressions(&base, &cand, 10.0).expect("exact 10% passes");
    assert!(pass.passed && pass.compared_names == 1 && pass.regressions.is_empty());
    assert_eq!((pass.baseline_spans, pass.candidate_spans), (4, 3));

    let unmatched = check_diff_regressions(&[span("a", 1_000)], &[span("b", 9_000)], 0.0).unwrap();
    assert!(unmatched.passed && unmatched.compared_names == 0);

    for bad in [
        check_diff_regressions(&[], &cand, 10.0),
        check_diff_regressions(&base, &[], 10.0),
        check_diff_regressions(&base, &cand, -0.1),
        check_diff_regressions(&base, &cand, f64::NAN),
        check_diff_regressions(&base, &cand, f64::INFINITY),
    ] {
        assert!(bad.is_err());
    }
}

#[test]
fn test_check_diff_flags_and_sorts_regressions_deterministically() {
    let base = vec![
        span("zeta", 2_000),
        span("alpha", 2_000),
        span("worst", 1_000),
        span("fast", 2_000),
    ];
    let cand = vec![
        span("zeta", 3_000),
        span("alpha", 3_000),
        span("worst", 2_000),
        span("fast", 1_000),
    ];
    let rep = check_diff_regressions(&base, &cand, 10.0).expect("detects regressions");
    assert!(!rep.passed && rep.compared_names == 4 && rep.regressions.len() == 3);
    assert_eq!(rep.regressions[0].name, "worst");
    assert!((rep.regressions[0].regression_pct - 100.0).abs() < 1e-6);
    assert_eq!(
        (
            rep.regressions[1].name.as_str(),
            rep.regressions[2].name.as_str()
        ),
        ("alpha", "zeta")
    );
    assert!((rep.regressions[1].delta_ms - 1.0).abs() < 1e-6);
}
