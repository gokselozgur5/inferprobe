use super::*;

fn span(name: &str, duration_us: u64) -> Span {
    Span::new(name, "infer", 0, duration_us, "gpu:0", 0)
}

#[test]
fn test_tail_latency_percentiles_ranking_and_tie_break() {
    let mut spans = vec![
        span("single", 4_500),
        span("tie_b", 2_000),
        span("tie_a", 2_000),
    ];
    for dur in [5_000, 1_000, 3_000, 2_000, 4_000] {
        spans.push(span("matmul", dur));
    }
    let rep = tail_latency_by_name(&spans, 3).expect("tail latency report");
    assert_eq!(
        (rep.total_spans, rep.unique_span_names, rep.limit),
        (8, 4, 3)
    );
    assert_eq!(rep.entries.len(), 3);
    assert_eq!(
        (
            rep.entries[0].rank,
            rep.entries[0].name.as_str(),
            rep.entries[0].count
        ),
        (1, "matmul", 5)
    );
    assert!((rep.entries[0].p50_ms - 3.0).abs() < 1e-9);
    assert!((rep.entries[0].p95_ms - 4.8).abs() < 1e-9);
    assert!((rep.entries[0].p99_ms - 4.96).abs() < 1e-9);
    assert!((rep.entries[0].max_ms - 5.0).abs() < 1e-9);
    assert_eq!(
        (rep.entries[1].rank, rep.entries[1].name.as_str()),
        (2, "single")
    );
    assert!(
        (rep.entries[1].p50_ms - 4.5).abs() < 1e-9 && (rep.entries[1].p99_ms - 4.5).abs() < 1e-9
    );
    assert_eq!(
        (rep.entries[2].rank, rep.entries[2].name.as_str()),
        (3, "tie_a")
    );
}

#[test]
fn test_tail_latency_rejections_and_formatting() {
    let zero = vec![span("b", 0), span("a", 0)];
    let zrep = tail_latency_by_name(&zero, 5).expect("zero durations valid");
    assert_eq!(
        (zrep.entries[0].name.as_str(), zrep.entries[0].p99_ms),
        ("a", 0.0)
    );
    assert!(tail_latency_by_name(&[], 5).is_err());
    assert!(tail_latency_by_name(&zero, 0).is_err());

    let spans = vec![
        span("op\"a\"", 1_500),
        span("gemm", 1_000),
        span("gemm", 3_000),
    ];
    let rep = tail_latency_by_name(&spans, 10).expect("formats report");
    let json = rep.to_json();
    assert!(json.contains("\"total_spans\":3,\"unique_span_names\":2,\"limit\":10"));
    assert!(json.contains("\"rank\":1,\"name\":\"gemm\",\"count\":2,\"p50_ms\":2.000,\"p95_ms\":2.900,\"p99_ms\":2.980,\"max_ms\":3.000"));
    assert!(json.contains("\"rank\":2,\"name\":\"op\\\"a\\\"\",\"count\":1,\"p50_ms\":1.500"));

    let text = rep.to_text();
    assert!(text.contains("inferprobe tail-latency (showing 2/2 span names, spans=3)"));
    assert!(
        text.contains("#1  p99=    2.980ms gemm [count=2, p50=2.000ms, p95=2.900ms, max=3.000ms]")
    );
    assert!(text
        .contains("#2  p99=    1.500ms op\"a\" [count=1, p50=1.500ms, p95=1.500ms, max=1.500ms]"));
}
