use super::*;

fn span(name: &str, start_us: u64, duration_us: u64) -> Span {
    Span::new(name, "infer", start_us, duration_us, "gpu:0", 0)
}

#[test]
fn test_check_max_idle_gap_validation_and_threshold() {
    assert!(check_max_idle_gap(&[], 1.0).is_err());
    for bad in [-0.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(check_max_idle_gap(&[span("a", 0, 10)], bad).is_err());
    }

    let c = check_max_idle_gap(&[span("a", 0, 100), span("b", 100, 50)], -0.0).unwrap();
    assert!(c.passed);
    assert_eq!(
        (c.total_spans, c.gap_count, c.exceeding_gap_count),
        (2, 0, 0)
    );
    assert_eq!((c.max_gap_ms, c.max_observed_gap_ms), (0.0, 0.0));

    let spans = vec![
        span("a", 0, 1_500),
        span("b", 1_000, 1_500),
        span("c", 4_500, 500),
        span("d", 8_000, 500),
        span("e", 9_500, 500),
    ];
    let exact = check_max_idle_gap(&spans, 3.0).unwrap();
    assert!(exact.passed);
    assert_eq!((exact.gap_count, exact.exceeding_gap_count), (3, 0));
    assert_eq!(exact.max_observed_gap_ms, 3.0);

    let fail = check_max_idle_gap(&spans, 1.5).unwrap();
    assert!(!fail.passed);
    assert_eq!(
        (fail.total_spans, fail.gap_count, fail.exceeding_gap_count),
        (5, 3, 2)
    );
    assert_eq!(fail.max_observed_gap_ms, 3.0);
    let g = &fail.exceeding_gaps;
    assert_eq!(
        (g.len(), g[0].rank, g[0].gap_ms, g[1].rank, g[1].gap_ms),
        (2, 1, 3.0, 2, 2.0)
    );
}
