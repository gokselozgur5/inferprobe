use super::*;

fn span(name: &str, stage: &str, device: &str) -> Span {
    Span::new(name, stage, 0, 1_000, device, 0)
}

#[test]
fn test_check_forbidden_names_validation_and_matching() {
    let spans = vec![
        span("preprocess", "in", "cpu"),
        span("debug_fallback_infer", "gpu", "gpu:0"),
        span("fallback_only", "out", "cpu"),
    ];
    for bad in [
        check_forbidden_names(&[], &["debug".into()]),
        check_forbidden_names(&spans, &[]),
        check_forbidden_names(&spans, &["".into()]),
        check_forbidden_names(&spans, &["debug".into(), "  \t\n ".into()]),
    ] {
        assert!(bad.is_err());
    }

    let ok = check_forbidden_names(&spans, &["unparam".into()]).unwrap();
    assert!(ok.passed && ok.total_spans == 3 && ok.violations.is_empty());

    let pats = vec!["fallback".into(), "debug".into(), "fallback".into()];
    let fail = check_forbidden_names(&spans, &pats).unwrap();
    assert!(!fail.passed && fail.total_spans == 3);
    assert_eq!(fail.patterns, vec!["debug", "fallback"]);
    assert_eq!(fail.violations.len(), 2);
    assert_eq!(
        fail.violations[0],
        NameViolation {
            index: 1,
            name: "debug_fallback_infer".into(),
            stage: "gpu".into(),
            device: "gpu:0".into(),
            matched_patterns: vec!["debug".into(), "fallback".into()],
        }
    );
    assert_eq!(
        (fail.violations[1].index, fail.violations[1].name.as_str()),
        (2, "fallback_only")
    );
    assert_eq!(fail.violations[1].matched_patterns, vec!["fallback"]);
}
