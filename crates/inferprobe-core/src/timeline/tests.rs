use super::*;

fn span(name: &str, start_us: u64, duration_us: u64) -> Span {
    Span::new(name, "infer", start_us, duration_us, "gpu:0", 0)
}

#[test]
fn test_analyze_timeline_concurrent_sequential_and_gaps() {
    let conc = vec![
        span("a", 0, 4_000),
        span("b", 1_000, 3_000),
        span("c", 2_000, 3_000),
    ];
    let rep = analyze_timeline(&conc).expect("concurrent timeline");
    assert_eq!(
        (rep.span_count, rep.min_start_us, rep.max_end_us),
        (3, 0, 5_000)
    );
    assert!((rep.wall_clock_ms - 5.0).abs() < 1e-9);
    assert!((rep.total_span_ms - 10.0).abs() < 1e-9);
    assert!((rep.concurrency_factor - 2.0).abs() < 1e-9);

    let gapped = vec![span("x", 1_000, 1_000), span("y", 5_000, 1_000)];
    let gap_rep = analyze_timeline(&gapped).expect("gapped timeline");
    assert!((gap_rep.wall_clock_ms - 5.0).abs() < 1e-9);
    assert!((gap_rep.total_span_ms - 2.0).abs() < 1e-9);
    assert!((gap_rep.concurrency_factor - 0.4).abs() < 1e-9);
}

#[test]
fn test_analyze_timeline_empty_zero_wall_and_formatters() {
    assert!(analyze_timeline(&[]).is_err());

    let zero = analyze_timeline(&[span("z0", 500, 0), span("z1", 500, 0)]).expect("zero wall");
    assert_eq!((zero.min_start_us, zero.max_end_us), (500, 500));
    assert_eq!(zero.wall_clock_ms, 0.0);
    assert_eq!(zero.concurrency_factor, 0.0);

    let seq = analyze_timeline(&[span("p", 1_000, 2_000), span("q", 3_000, 2_000)]).unwrap();
    assert_eq!(
        seq.to_json(),
        "{\"span_count\":2,\"min_start_us\":1000,\"max_end_us\":5000,\"wall_clock_ms\":4.000,\"total_span_ms\":4.000,\"concurrency_factor\":1.000}"
    );
    assert_eq!(
        seq.to_text(),
        "inferprobe timeline (spans=2, window=1000..5000us)\nwall_clock: 4.000ms | total_span: 4.000ms | concurrency: 1.000x\n"
    );
}
