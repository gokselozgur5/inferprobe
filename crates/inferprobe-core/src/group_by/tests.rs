use super::*;

fn span(name: &str, duration_us: u64) -> Span {
    Span::new(name, "infer", 0, duration_us, "gpu:0", 0)
}

#[test]
fn test_group_spans_aggregation_sort_modes_and_tie_break() {
    let spans = vec![
        span("beta", 3_000),
        span("alpha", 1_000),
        span("alpha", 5_000),
        span("gamma", 2_000),
        span("gamma", 2_000),
        span("gamma", 2_000),
        span("zeta", 6_000),
    ];
    let by_total = group_spans(&spans, GroupSortBy::Total, 2).expect("total");
    assert_eq!((by_total.total_spans, by_total.unique_span_names), (7, 4));
    assert!((by_total.total_duration_ms - 21.0).abs() < 1e-6);
    assert_eq!(by_total.entries[0].name, "alpha");
    assert_eq!(by_total.entries[1].name, "gamma");
    assert_eq!(by_total.entries[0].count, 2);
    assert!((by_total.entries[0].avg_ms - 3.0).abs() < 1e-6);
    assert!((by_total.entries[0].max_ms - 5.0).abs() < 1e-6);

    let by_count = group_spans(&spans, GroupSortBy::Count, 4).expect("count");
    let names_count: Vec<&str> = by_count.entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names_count, vec!["gamma", "alpha", "beta", "zeta"]);

    let by_avg = group_spans(&spans, GroupSortBy::Avg, 4).expect("avg");
    let names_avg: Vec<&str> = by_avg.entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names_avg, vec!["zeta", "alpha", "beta", "gamma"]);

    let by_max = group_spans(&spans, GroupSortBy::Max, 4).expect("max");
    let names_max: Vec<&str> = by_max.entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names_max, vec!["zeta", "alpha", "beta", "gamma"]);
}
