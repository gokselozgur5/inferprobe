use super::*;

fn spans(count: usize) -> Vec<Span> {
    (0..count)
        .map(|i| Span::new(format!("s{i}"), "infer", (i as u64) * 100, 50, "gpu:0", 0))
        .collect()
}

#[test]
fn test_check_span_count_validation_and_bounds() {
    assert!(check_span_count(&[], Some(1), None).is_err());
    assert!(check_span_count(&spans(2), None, None).is_err());
    assert!(check_span_count(&spans(2), Some(0), None).is_err());
    assert!(check_span_count(&spans(2), None, Some(0)).is_err());
    assert!(check_span_count(&spans(2), Some(4), Some(2)).is_err());

    let min_ok = check_span_count(&spans(2), Some(2), None).unwrap();
    assert!(min_ok.passed && min_ok.span_count == 2);
    assert!(!check_span_count(&spans(1), Some(2), None).unwrap().passed);

    let max_ok = check_span_count(&spans(3), None, Some(3)).unwrap();
    assert!(max_ok.passed && max_ok.span_count == 3);
    assert!(!check_span_count(&spans(4), None, Some(3)).unwrap().passed);

    let exact = check_span_count(&spans(3), Some(3), Some(3)).unwrap();
    assert!(exact.passed && exact.min_count == Some(3) && exact.max_count == Some(3));
    assert!(
        !check_span_count(&spans(2), Some(3), Some(5))
            .unwrap()
            .passed
    );
    assert!(
        !check_span_count(&spans(6), Some(3), Some(5))
            .unwrap()
            .passed
    );
}

#[test]
fn test_check_count_report_json_and_text_formatters() {
    let both = check_span_count(&spans(3), Some(2), Some(5)).unwrap();
    assert_eq!(
        both.to_json(),
        r#"{"passed":true,"span_count":3,"min_count":2,"max_count":5}"#
    );
    let bt = both.to_text();
    assert!(bt.contains("inferprobe check-count (spans=3, min=2, max=5)"));
    assert!(bt.contains("STATUS: PASSED (min=2 <= span_count=3 <= max=5)"));

    let min_fail = check_span_count(&spans(1), Some(3), None).unwrap();
    assert_eq!(
        min_fail.to_json(),
        r#"{"passed":false,"span_count":1,"min_count":3,"max_count":null}"#
    );
    assert!(min_fail
        .to_text()
        .contains("STATUS: FAILED (span_count=1 < min=3)"));

    let max_ok = check_span_count(&spans(2), None, Some(4)).unwrap();
    assert_eq!(
        max_ok.to_json(),
        r#"{"passed":true,"span_count":2,"min_count":null,"max_count":4}"#
    );
    assert!(max_ok
        .to_text()
        .contains("STATUS: PASSED (span_count=2 <= max=4)"));

    let max_fail = check_span_count(&spans(5), None, Some(4)).unwrap();
    assert!(max_fail
        .to_text()
        .contains("STATUS: FAILED (span_count=5 > max=4)"));
}

#[test]
fn test_check_count_exact_equality_and_empty_spans() {
    let exact = check_span_count(&spans(3), Some(3), Some(3)).unwrap();
    assert!(exact.passed);
    assert_eq!(exact.span_count, 3);

    let empty_ok = check_span_count(&[], Some(0), Some(0)).unwrap();
    assert!(empty_ok.passed);
    assert_eq!(empty_ok.span_count, 0);

    let empty_fail = check_span_count(&[], Some(1), None).unwrap();
    assert!(!empty_fail.passed);
}

#[test]
fn test_check_count_rejects_inverted_bounds_and_missing_bounds() {
    assert!(check_span_count(&spans(2), None, None).is_err());
    assert!(check_span_count(&spans(2), Some(5), Some(3)).is_err());
}
