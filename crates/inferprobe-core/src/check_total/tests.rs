use super::*;

fn span(name: &str, start_us: u64, duration_us: u64) -> Span {
    Span::new(name, "infer", start_us, duration_us, "gpu:0", 0)
}

#[test]
fn test_check_total_duration_validation_and_thresholds() {
    assert!(check_total_duration(&[], 10.0).is_err());
    for bad in [-0.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(check_total_duration(&[span("a", 0, 100)], bad).is_err());
    }

    let zero = check_total_duration(&[span("z", 500, 0)], -0.0).unwrap();
    assert!(zero.passed && zero.max_total_ms == 0.0 && zero.max_total_ms.is_sign_positive());
    assert_eq!(
        (zero.span_count, zero.total_duration_ms, zero.wall_clock_ms),
        (1, 0.0, 0.0)
    );

    let parallel = vec![span("a", 1_000, 2_000), span("b", 1_500, 3_000)];
    let exact = check_total_duration(&parallel, 5.0).unwrap();
    assert!(exact.passed);
    assert_eq!(exact.span_count, 2);
    assert!((exact.total_duration_ms - 5.0).abs() < 1e-9);
    assert!((exact.wall_clock_ms - 3.5).abs() < 1e-9);

    let gapped = vec![span("a", 0, 1_000), span("b", 4_000, 1_500)];
    let breach = check_total_duration(&gapped, 2.0).unwrap();
    assert!(!breach.passed);
    assert!((breach.total_duration_ms - 2.5).abs() < 1e-9);
    assert!((breach.wall_clock_ms - 5.5).abs() < 1e-9);
}
