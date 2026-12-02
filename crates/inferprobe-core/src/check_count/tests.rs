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
