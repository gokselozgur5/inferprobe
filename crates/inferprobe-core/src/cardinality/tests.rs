use super::*;

fn span(name: &str) -> Span {
    Span::new(name, "infer", 0, 1_000, "gpu:0", 0)
}

#[test]
fn test_analyze_cardinality_counts_tie_break_limit_and_gate() {
    let spans = vec![
        span("beta"),
        span("infer"),
        span("alpha"),
        span("infer"),
        span("beta"),
        span("alpha"),
        span("infer"),
        span("tail"),
    ];
    let limited = analyze_cardinality(&spans, None, 2).unwrap();
    assert_eq!(
        limited,
        CardinalityReport {
            passed: true,
            total_spans: 8,
            unique_names: 4,
            max_unique: None,
            limit: 2,
            top_names: vec![
                CardinalityNameCount {
                    name: "infer".into(),
                    count: 3,
                },
                CardinalityNameCount {
                    name: "alpha".into(),
                    count: 2,
                },
            ],
        }
    );
    assert!(analyze_cardinality(&spans, Some(4), 10).unwrap().passed);
    assert!(analyze_cardinality(&spans, Some(5), 10).unwrap().passed);
    assert!(!analyze_cardinality(&spans, Some(3), 10).unwrap().passed);
    assert_eq!(
        analyze_cardinality(&[span("solo")], Some(1), 1)
            .unwrap()
            .unique_names,
        1
    );
}
