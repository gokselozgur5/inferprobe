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
