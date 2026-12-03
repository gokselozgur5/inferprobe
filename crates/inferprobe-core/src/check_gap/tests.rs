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

#[test]
fn test_check_gap_report_json_and_text_formatters() {
    let pass = check_max_idle_gap(&[span("a", 0, 500), span("b", 1_000, 500)], 1.0).unwrap();
    assert_eq!(
        pass.to_json(),
        "{\"passed\":true,\"total_spans\":2,\"gap_count\":1,\"max_gap_ms\":1.000,\"max_observed_gap_ms\":0.500,\"exceeding_gap_count\":0,\"exceeding_gaps\":[]}"
    );
    let pt = pass.to_text();
    assert!(pt.contains("inferprobe check-gap (spans=2, gaps=1, max_gap_ms=1.000ms, max_observed_gap_ms=0.500ms, exceeding=0)"));
    assert!(pt.contains(
        "STATUS: PASSED (max_observed_gap_ms=0.500ms <= max_gap_ms=1.000ms, 0/1 gaps exceeded)"
    ));

    let fail = check_max_idle_gap(&[span("a", 0, 500), span("b", 2_500, 500)], 1.5).unwrap();
    let fj = fail.to_json();
    assert!(fj.contains("\"passed\":false,\"total_spans\":2,\"gap_count\":1,\"max_gap_ms\":1.500,\"max_observed_gap_ms\":2.000,\"exceeding_gap_count\":1"));
    assert!(fj.contains(
        "\"exceeding_gaps\":[{\"rank\":1,\"start_us\":500,\"end_us\":2500,\"gap_ms\":2.000}]"
    ));
    let ft = fail.to_text();
    assert!(ft.contains("[FAIL] #1 2.000ms [500..2500us] > 1.500ms"));
    assert!(ft.contains(
        "STATUS: FAILED (max_observed_gap_ms=2.000ms > max_gap_ms=1.500ms, 1/1 gaps exceeded)"
    ));
}

#[test]
fn test_check_gap_exact_boundary_and_multiple_exceeding_gaps() {
    let boundary = check_max_idle_gap(&[span("a", 0, 500), span("b", 1_500, 500)], 1.0).unwrap();
    assert!(boundary.passed);
    assert_eq!(boundary.gap_count, 1);
    assert_eq!(boundary.exceeding_gap_count, 0);
    assert!((boundary.max_observed_gap_ms - 1.0).abs() < 1e-9);

    let overlapping = check_max_idle_gap(
        &[span("a", 0, 2_000), span("b", 500, 1_000), span("c", 1_800, 500)],
        0.5,
    )
    .unwrap();
    assert!(overlapping.passed);
    assert_eq!(overlapping.gap_count, 0);
    assert!((overlapping.max_observed_gap_ms - 0.0).abs() < 1e-9);

    let multi = check_max_idle_gap(
        &[span("a", 0, 100), span("b", 1_100, 100), span("c", 3_200, 100)],
        0.5,
    )
    .unwrap();
    assert!(!multi.passed);
    assert_eq!(multi.gap_count, 2);
    assert_eq!(multi.exceeding_gap_count, 2);
    assert_eq!(multi.exceeding_gaps[0].rank, 1);
    assert!((multi.exceeding_gaps[0].gap_ms - 2.0).abs() < 1e-9);
    assert_eq!(multi.exceeding_gaps[1].rank, 2);
    assert!((multi.exceeding_gaps[1].gap_ms - 1.0).abs() < 1e-9);
}

#[test]
fn test_check_gap_single_span_and_zero_duration() {
    let single = check_max_idle_gap(&[span("only", 100, 0)], 0.0).unwrap();
    assert!(single.passed);
    assert_eq!(single.total_spans, 1);
    assert_eq!(single.gap_count, 0);
    assert_eq!(single.exceeding_gap_count, 0);
    assert!((single.max_observed_gap_ms - 0.0).abs() < 1e-9);

    let zero_dur = check_max_idle_gap(&[span("a", 0, 0), span("b", 1_000, 0)], 0.5).unwrap();
    assert!(!zero_dur.passed);
    assert_eq!(zero_dur.gap_count, 1);
    assert_eq!(zero_dur.exceeding_gap_count, 1);
    assert!((zero_dur.max_observed_gap_ms - 1.0).abs() < 1e-9);
}

#[test]
fn test_check_gap_unsorted_spans_and_sub_ms_threshold() {
    let spans = vec![
        span("late", 3_000, 500),
        span("early", 0, 500),
        span("mid", 1_000, 500),
    ];
    let report = check_max_idle_gap(&spans, 1.0).unwrap();
    assert!(!report.passed);
    assert_eq!(report.gap_count, 2);
    assert_eq!(report.exceeding_gap_count, 1);
    assert!((report.max_observed_gap_ms - 1.5).abs() < 1e-9);
    assert_eq!(report.exceeding_gaps[0].start_us, 1_500);
    assert_eq!(report.exceeding_gaps[0].end_us, 3_000);
}
