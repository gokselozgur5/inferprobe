use super::*;

fn span(name: &str, start_us: u64) -> Span {
    Span::new(name, "stage", start_us, 100, "cpu", 0)
}

#[test]
fn test_check_monotonic_order_empty_and_valid_traces() {
    assert!(check_monotonic_order(&[]).is_err());

    let single = check_monotonic_order(&[span("only", 50)]).unwrap();
    assert!(single.passed && single.total_spans == 1 && single.violation_count == 0);

    let ordered = [span("a", 0), span("b", 100), span("c", 100), span("d", 250)];
    let ok = check_monotonic_order(&ordered).unwrap();
    assert!(
        ok.passed && ok.total_spans == 4 && ok.violation_count == 0 && ok.violations.is_empty()
    );
}

#[test]
fn test_check_monotonic_order_records_all_regressions() {
    let spans = [
        span("s0", 100),
        span("s1", 200),
        span("s2_skew", 150),
        span("s3_eq", 150),
        span("s4_skew", 90),
    ];
    let rep = check_monotonic_order(&spans).unwrap();
    assert!(!rep.passed && rep.total_spans == 5 && rep.violation_count == 2);
    let v0 = OrderViolation {
        index: 2,
        name: "s2_skew".into(),
        start_us: 150,
        prev_start_us: 200,
    };
    assert_eq!(rep.violations[0], v0);
    assert_eq!(
        (
            rep.violations[1].index,
            rep.violations[1].start_us,
            rep.violations[1].prev_start_us
        ),
        (4, 90, 150)
    );
    assert_eq!(rep.violations[1].name, "s4_skew");
}

#[test]
fn test_check_order_report_json_and_text_formatting() {
    let ok = check_monotonic_order(&[span("infer", 10), span("post", 20)]).unwrap();
    assert_eq!(
        ok.to_json(),
        "{\"passed\":true,\"total_spans\":2,\"violation_count\":0,\"violations\":[]}"
    );
    assert!(ok.to_text().contains(
        "inferprobe check-order (spans=2, violations=0)\nSTATUS: PASSED (0/2 spans out of order)"
    ));

    let fail = check_monotonic_order(&[span("first", 500), span("op\"\\skew", 300)]).unwrap();
    let json = fail.to_json();
    assert!(json.contains("\"passed\":false,\"total_spans\":2,\"violation_count\":1"));
    assert!(json.contains(
        "\"index\":1,\"name\":\"op\\\"\\\\skew\",\"start_us\":300,\"prev_start_us\":500"
    ));
    let text = fail.to_text();
    assert!(text.contains("[FAIL] #1 op\"\\skew: start_us 300 < prev_start_us 500"));
    assert!(text.contains("STATUS: FAILED (1/2 spans out of order)"));
}

#[test]
fn test_check_order_single_span_and_equal_timestamps() {
    let single = check_monotonic_order(&[span("only", 42)]).unwrap();
    assert!(single.passed);
    assert_eq!(single.total_spans, 1);
    assert_eq!(single.violation_count, 0);

    let equal = check_monotonic_order(&[span("a", 100), span("b", 100), span("c", 100)]).unwrap();
    assert!(equal.passed);
    assert_eq!(equal.total_spans, 3);
    assert_eq!(equal.violation_count, 0);
}

#[test]
fn test_check_order_empty_rejection_and_multiple_violations() {
    assert!(check_monotonic_order(&[]).is_err());

    let spans = vec![span("s0", 300), span("s1", 200), span("s2", 100)];
    let rep = check_monotonic_order(&spans).unwrap();
    assert!(!rep.passed);
    assert_eq!(rep.violation_count, 2);
    assert_eq!(rep.violations[0].index, 1);
    assert_eq!(rep.violations[1].index, 2);
}
