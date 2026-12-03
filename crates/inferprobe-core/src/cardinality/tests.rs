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

#[test]
fn test_cardinality_validation_and_formatters() {
    assert!(analyze_cardinality(&[], None, 10).is_err());
    assert!(analyze_cardinality(&[], Some(5), 10).is_err());
    assert!(analyze_cardinality(&[span("a")], None, 0).is_err());
    assert!(analyze_cardinality(&[span("a")], Some(0), 10).is_err());

    let spans = vec![span("req\"1"), span("req\"1"), span("b")];
    let no_gate = analyze_cardinality(&spans, None, 10).unwrap();
    assert_eq!(
        no_gate.to_json(),
        "{\"passed\":true,\"total_spans\":3,\"unique_names\":2,\"max_unique\":null,\"limit\":10,\"top_names\":[{\"name\":\"req\\\"1\",\"count\":2},{\"name\":\"b\",\"count\":1}]}"
    );
    assert!(!no_gate.to_text().contains("STATUS:"));

    let pass = analyze_cardinality(&spans, Some(2), 1).unwrap();
    let pass_text = pass.to_text();
    assert!(pass_text.contains("inferprobe cardinality (showing 1/2 unique names, spans=3)"));
    assert!(pass_text.contains("#1       2x req\"1"));
    assert!(pass_text.contains("STATUS: PASSED (unique_names=2 <= max_unique=2)"));

    let fail = analyze_cardinality(&spans, Some(1), 10).unwrap();
    assert!(!fail.passed && fail.to_json().contains("\"passed\":false"));
    assert!(fail
        .to_text()
        .contains("STATUS: FAILED (unique_names=2 > max_unique=1)"));
}

#[test]
fn test_cardinality_tie_break_and_limit_exceeding_unique() {
    let spans = vec![span("z"), span("a"), span("m"), span("a"), span("z")];
    let report = analyze_cardinality(&spans, Some(3), 10).unwrap();
    assert!(report.passed);
    assert_eq!(report.total_spans, 5);
    assert_eq!(report.unique_names, 3);
    assert_eq!(report.top_names.len(), 3);
    assert_eq!(report.top_names[0].name, "a");
    assert_eq!(report.top_names[0].count, 2);
    assert_eq!(report.top_names[1].name, "z");
    assert_eq!(report.top_names[1].count, 2);
    assert_eq!(report.top_names[2].name, "m");
    assert_eq!(report.top_names[2].count, 1);

    let single = analyze_cardinality(&[span("only")], Some(1), 5).unwrap();
    assert!(single.passed);
    assert_eq!(single.unique_names, 1);
    assert_eq!(single.top_names.len(), 1);
}
