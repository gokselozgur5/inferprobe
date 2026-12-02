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
