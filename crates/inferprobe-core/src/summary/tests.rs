use super::*;

fn span(name: &str, duration_us: u64, rss_kb: u64) -> Span {
    Span::new(name, "infer", 0, duration_us, "gpu:0", rss_kb)
}

#[test]
fn test_summarize_trace_metrics_percentiles_and_tie_break() {
    let spans = vec![
        span("prep", 1_000, 2_048),
        span("matmul", 3_000, 8_192),
        span("matmul", 2_000, 4_096),
        span("tail_b", 5_000, 0),
        span("tail_a", 5_000, 6_144),
    ];
    let rep = summarize_trace(&spans).expect("summary report");
    assert_eq!((rep.span_count, rep.unique_names), (5, 4));
    assert!((rep.total_duration_ms - 16.0).abs() < 1e-9);
    assert!((rep.p50_ms - 3.0).abs() < 1e-9);
    assert!((rep.p95_ms - 5.0).abs() < 1e-9);
    assert!((rep.p99_ms - 5.0).abs() < 1e-9);
    assert_eq!(rep.peak_rss_kb, Some(8_192));
    assert_eq!(rep.slowest_span_name, "tail_a");
    assert!((rep.slowest_duration_ms - 5.0).abs() < 1e-9);
}

#[test]
fn test_summarize_trace_empty_and_zero_rss() {
    assert!(summarize_trace(&[]).is_err());
    let spans = vec![span("only", 2_500, 0), span("fast", 500, 0)];
    let rep = summarize_trace(&spans).expect("zero rss summary");
    assert_eq!(rep.peak_rss_kb, None);
    assert_eq!(rep.slowest_span_name, "only");
    assert!((rep.p50_ms - 1.5).abs() < 1e-9);
}
