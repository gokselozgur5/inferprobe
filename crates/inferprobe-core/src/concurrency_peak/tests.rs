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
