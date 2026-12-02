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

#[test]
fn test_group_spans_zero_duration_rejections_and_sort_parse() {
    let zero = vec![span("b", 0), span("a", 0)];
    let rep = group_spans(&zero, GroupSortBy::Total, 5).expect("zero durations valid");
    assert_eq!(rep.entries[0].name, "a");
    assert_eq!(rep.entries[0].share_pct, 0.0);
    assert!(group_spans(&[], GroupSortBy::Total, 5).is_err());
    assert!(group_spans(&zero, GroupSortBy::Total, 0).is_err());
    assert_eq!(GroupSortBy::parse("avg"), Ok(GroupSortBy::Avg));
    assert!(GroupSortBy::parse("p99").is_err());
}

#[test]
fn test_group_by_report_json_and_text_formatting() {
    let spans = vec![
        span("op\"a\"", 1_500),
        span("gemm", 2_000),
        span("gemm", 2_500),
    ];
    let rep = group_spans(&spans, GroupSortBy::Total, 10).expect("formats report");
    let json = rep.to_json();
    assert!(json.contains("\"total_spans\":3,\"unique_span_names\":2,\"limit\":10"));
    assert!(json.contains("\"sort_by\":\"total\",\"total_duration_ms\":6.000"));
    assert!(json.contains("\"rank\":1,\"name\":\"gemm\",\"count\":2,\"total_ms\":4.500"));
    assert!(json.contains("\"avg_ms\":2.250,\"max_ms\":2.500,\"share_pct\":75.00"));
    assert!(json.contains("\"rank\":2,\"name\":\"op\\\"a\\\"\",\"count\":1,\"total_ms\":1.500"));

    let text = rep.to_text();
    assert!(text.contains(
        "inferprobe group-by (showing 2/2 span names, spans=3, sort_by=total, total=6.000ms)"
    ));
    assert!(text.contains("#1      4.500ms ( 75.0%) gemm [count=2, avg=2.250ms, max=2.500ms]"));
    assert!(text.contains("#2      1.500ms ( 25.0%) op\"a\" [count=1, avg=1.500ms, max=1.500ms]"));
}
