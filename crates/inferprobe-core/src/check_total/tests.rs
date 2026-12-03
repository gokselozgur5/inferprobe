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

#[test]
fn test_check_total_report_json_and_text_formatters() {
    let pass = check_total_duration(&[span("a", 0, 1_500), span("b", 1_000, 1_500)], 4.0).unwrap();
    assert_eq!(
        pass.to_json(),
        "{\"passed\":true,\"span_count\":2,\"total_duration_ms\":3.000,\"wall_clock_ms\":2.500,\"max_total_ms\":4.000}"
    );
    let pt = pass.to_text();
    assert!(pt.contains(
        "inferprobe check-total (spans=2, total_duration_ms=3.000ms, wall_clock_ms=2.500ms, max_total_ms=4.000ms)"
    ));
    assert!(pt.contains("STATUS: PASSED (total_duration_ms=3.000ms <= max_total_ms=4.000ms)"));

    let fail = check_total_duration(&[span("a", 0, 2_000), span("b", 3_000, 1_500)], 3.0).unwrap();
    assert_eq!(
        fail.to_json(),
        "{\"passed\":false,\"span_count\":2,\"total_duration_ms\":3.500,\"wall_clock_ms\":4.500,\"max_total_ms\":3.000}"
    );
    let ft = fail.to_text();
    assert!(ft.contains("STATUS: FAILED (total_duration_ms=3.500ms > max_total_ms=3.000ms)"));
}

#[test]
fn test_check_total_boundary_zero_duration_and_rejections() {
    let exact = check_total_duration(&[span("a", 100, 1_000)], 1.0).unwrap();
    assert!(exact.passed);
    assert_eq!(exact.span_count, 1);
    assert!((exact.total_duration_ms - 1.0).abs() < 1e-9);
    assert!((exact.wall_clock_ms - 1.0).abs() < 1e-9);

    let zero_dur = check_total_duration(&[span("a", 500, 0), span("b", 500, 0)], 0.0).unwrap();
    assert!(zero_dur.passed);
    assert_eq!(zero_dur.span_count, 2);
    assert!((zero_dur.total_duration_ms - 0.0).abs() < 1e-9);
    assert!((zero_dur.wall_clock_ms - 0.0).abs() < 1e-9);

    for bad in [f64::NEG_INFINITY, f64::INFINITY, f64::NAN, -0.001] {
        assert!(check_total_duration(&[span("a", 0, 100)], bad).is_err());
    }
    assert!(check_total_duration(&[], 1.0).is_err());
}

#[test]
fn test_check_total_overlapping_spans_exceeds_wall_clock() {
    let spans = vec![span("a", 0, 2_000), span("b", 500, 2_000)];
    let rep = check_total_duration(&spans, 3.0).unwrap();
    assert!(!rep.passed);
    assert_eq!(rep.span_count, 2);
    assert!((rep.total_duration_ms - 4.0).abs() < 1e-9);
    assert!((rep.wall_clock_ms - 2.5).abs() < 1e-9);
}

#[test]
fn test_check_total_negative_zero_budget_and_pass_text() {
    let pass = check_total_duration(&[span("a", 0, 0)], -0.0).unwrap();
    assert!(pass.passed);
    assert!((pass.max_total_ms - 0.0).abs() < 1e-9);
    let text = pass.to_text();
    assert!(text.contains("STATUS: PASSED (total_duration_ms=0.000ms <= max_total_ms=0.000ms)"));
}
