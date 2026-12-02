use super::*;

fn span(name: &str, dur_us: u64, rss_kb: u64) -> Span {
    Span::new(name, "stage", 0, dur_us, "gpu:0", rss_kb)
}

#[test]
fn test_check_trace_outliers_pass_and_validation() {
    let spans = vec![span("ok", 5_000, 32 * 1024)];
    let exact = check_trace_outliers(&spans, Some(5.0), Some(32.0)).unwrap();
    assert!(exact.passed && exact.violations.is_empty() && exact.total_spans == 1);
    assert!(
        check_trace_outliers(&[span("z", 0, 0)], Some(0.0), Some(0.0))
            .unwrap()
            .passed
    );

    for bad in [
        check_trace_outliers(&[], Some(5.0), None),
        check_trace_outliers(&spans, None, None),
        check_trace_outliers(&spans, Some(-0.1), None),
        check_trace_outliers(&spans, None, Some(-1.0)),
        check_trace_outliers(&spans, Some(f64::NAN), None),
        check_trace_outliers(&spans, None, Some(f64::INFINITY)),
    ] {
        assert!(bad.is_err());
    }
}

#[test]
fn test_check_trace_outliers_collects_all_violations() {
    let spans = vec![
        span("ok", 2_000, 16 * 1024),
        span("slow", 6_500, 16 * 1024),
        span("heavy", 2_000, 48 * 1024),
        span("both", 8_000, 64 * 1024),
    ];
    let rep = check_trace_outliers(&spans, Some(5.0), Some(32.0)).unwrap();
    assert!(!rep.passed && rep.total_spans == 4 && rep.violations.len() == 3);
    assert_eq!(
        (rep.violations[0].index, rep.violations[0].name.as_str()),
        (1, "slow")
    );
    assert_eq!(
        (rep.violations[1].index, rep.violations[1].name.as_str()),
        (2, "heavy")
    );
    assert_eq!(
        (rep.violations[2].index, rep.violations[2].name.as_str()),
        (3, "both")
    );
    assert_eq!(rep.violations[0].reasons.len(), 1);
    assert_eq!(rep.violations[2].reasons.len(), 2);
}
