use super::*;

fn span(name: &str, start_us: u64, duration_us: u64) -> Span {
    Span::new(name, "infer", start_us, duration_us, "gpu:0", 0)
}

#[test]
fn test_analyze_concurrency_peak_sweep_line_and_touching_boundaries() {
    let overlapping = vec![
        span("c", 2_000, 3_000),
        span("a", 0, 4_000),
        span("b", 1_000, 3_000),
    ];
    let rep = analyze_concurrency_peak(&overlapping, None).unwrap();
    assert_eq!(
        rep,
        ConcurrencyPeakReport {
            passed: true,
            total_spans: 3,
            peak_concurrent: 3,
            peak_at_us: 2_000,
            max_concurrent: None,
        }
    );

    let sequential = vec![span("p", 100, 200), span("q", 300, 200)];
    let seq = analyze_concurrency_peak(&sequential, Some(1)).unwrap();
    assert_eq!((seq.peak_concurrent, seq.peak_at_us), (1, 100));
    assert!(seq.passed);
}

#[test]
fn test_analyze_concurrency_peak_ties_and_zero_duration_spans() {
    let tied = vec![
        span("a", 10, 30),
        span("b", 20, 30),
        span("c", 100, 40),
        span("d", 110, 40),
    ];
    let tie_rep = analyze_concurrency_peak(&tied, None).unwrap();
    assert_eq!((tie_rep.peak_concurrent, tie_rep.peak_at_us), (2, 20));

    let zero_and_later = vec![span("z0", 500, 0), span("z1", 500, 0), span("p", 600, 200)];
    let zero_rep = analyze_concurrency_peak(&zero_and_later, None).unwrap();
    assert_eq!((zero_rep.peak_concurrent, zero_rep.peak_at_us), (2, 500));

    let overlap_zero = vec![span("bg", 0, 1_000), span("pulse", 500, 0)];
    let pulse_rep = analyze_concurrency_peak(&overlap_zero, None).unwrap();
    assert_eq!((pulse_rep.peak_concurrent, pulse_rep.peak_at_us), (2, 500));
}

#[test]
fn test_concurrency_peak_gating_validation_and_formatters() {
    assert!(analyze_concurrency_peak(&[], None).is_err());
    assert!(analyze_concurrency_peak(&[], Some(2)).is_err());
    assert!(analyze_concurrency_peak(&[span("a", 0, 10)], Some(0)).is_err());

    let spans = vec![span("a", 0, 100), span("b", 50, 100), span("c", 75, 50)];
    let pass_exact = analyze_concurrency_peak(&spans, Some(3)).unwrap();
    assert!(pass_exact.passed);
    assert_eq!(
        pass_exact.to_json(),
        "{\"passed\":true,\"total_spans\":3,\"peak_concurrent\":3,\"peak_at_us\":75,\"max_concurrent\":3}"
    );
    assert!(pass_exact
        .to_text()
        .contains("STATUS: PASSED (peak_concurrent=3 <= max_concurrent=3)"));

    let fail = analyze_concurrency_peak(&spans, Some(2)).unwrap();
    assert!(!fail.passed);
    assert!(fail
        .to_text()
        .contains("STATUS: FAILED (peak_concurrent=3 > max_concurrent=2)"));

    let no_limit = analyze_concurrency_peak(
        &[
            span("m", u64::MAX - 5, 100),
            span("n", u64::MAX - 2, 100),
            span("p", u64::MAX, 10),
        ],
        None,
    )
    .unwrap();
    assert_eq!(
        (no_limit.peak_concurrent, no_limit.peak_at_us),
        (2, u64::MAX - 2)
    );
    assert!(no_limit.to_json().contains("\"max_concurrent\":null"));
    assert!(!no_limit.to_text().contains("STATUS:"));
}

#[test]
fn test_concurrency_peak_adjacent_zero_duration_and_rejections() {
    assert!(analyze_concurrency_peak(&[], None).is_err());
    assert!(analyze_concurrency_peak(&[span("a", 0, 10)], Some(0)).is_err());

    let adjacent = analyze_concurrency_peak(
        &[span("a", 0, 100), span("b", 100, 100), span("c", 200, 50)],
        Some(1),
    )
    .unwrap();
    assert!(adjacent.passed);
    assert_eq!(adjacent.peak_concurrent, 1);
    assert_eq!(adjacent.peak_at_us, 0);

    let zero_dur = analyze_concurrency_peak(
        &[span("z1", 50, 0), span("z2", 50, 0), span("a", 40, 20)],
        Some(3),
    )
    .unwrap();
    assert!(zero_dur.passed);
    assert!(zero_dur.peak_concurrent >= 1);
}
