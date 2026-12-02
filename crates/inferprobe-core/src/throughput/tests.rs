use super::*;

fn span(name: &str, start_us: u64, duration_us: u64) -> Span {
    Span::new(name, "infer", start_us, duration_us, "gpu:0", 0)
}

#[test]
fn test_analyze_throughput_metrics_and_threshold_boundaries() {
    let spans = vec![
        span("c", 5_000, 5_000),
        span("a", 0, 4_000),
        span("b", 2_000, 3_000),
        span("d", 8_000, 1_000),
    ];
    let no_limit = analyze_throughput(&spans, None).unwrap();
    assert_eq!(
        no_limit,
        ThroughputReport {
            passed: true,
            span_count: 4,
            wall_clock_ms: 10.0,
            ops_per_sec: 400.0,
            min_ops_per_sec: None,
        }
    );
    assert!(analyze_throughput(&spans, Some(400.0)).unwrap().passed);
    assert!(!analyze_throughput(&spans, Some(400.001)).unwrap().passed);

    let instants = vec![span("z0", 1_000, 0), span("z1", 3_000, 0)];
    let inst_rep = analyze_throughput(&instants, Some(1_000.0)).unwrap();
    assert!(inst_rep.passed);
    assert_eq!(
        (inst_rep.wall_clock_ms, inst_rep.ops_per_sec),
        (2.0, 1_000.0)
    );

    let sat = analyze_throughput(&[span("s", 0, u64::MAX), span("t", 1, 10)], None).unwrap();
    assert!(sat.ops_per_sec.is_finite() && sat.wall_clock_ms > 0.0);
}
