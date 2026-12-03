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

#[test]
fn test_check_names_report_json_and_text_formatting() {
    let ok = check_forbidden_names(&[span("infer", "gpu", "gpu:0")], &["dbg".into()]).unwrap();
    assert_eq!(
        ok.to_json(),
        "{\"passed\":true,\"total_spans\":1,\"violation_count\":0,\"patterns\":[\"dbg\"],\"violations\":[]}"
    );
    assert!(ok
        .to_text()
        .contains("inferprobe check-names (spans=1, patterns=1, violations=0)\nSTATUS: PASSED (0/1 spans violated)"));

    let bad = vec![span("op\"dbg", "s\\1", "gpu:0"), span("ok", "out", "cpu")];
    let fail = check_forbidden_names(&bad, &["dbg".into()]).unwrap();
    let json = fail.to_json();
    assert!(json.contains("\"passed\":false,\"total_spans\":2,\"violation_count\":1"));
    assert!(json.contains("\"name\":\"op\\\"dbg\",\"stage\":\"s\\\\1\",\"device\":\"gpu:0\",\"matched_patterns\":[\"dbg\"]"));
    let text = fail.to_text();
    assert!(text.contains("[FAIL] #0 op\"dbg [stage=s\\1, device=gpu:0]: matched [dbg]"));
    assert!(text.contains("STATUS: FAILED (1/2 spans violated)"));
}

#[test]
fn test_check_forbidden_names_case_and_boundary_matching() {
    let spans = vec![
        span("Debug_start", "in", "cpu"),
        span("mid_debug_op", "gpu", "gpu:0"),
        span("end_debug", "out", "cpu"),
    ];
    let rep = check_forbidden_names(&spans, &["debug".into()]).unwrap();
    assert!(!rep.passed);
    assert_eq!(rep.violations.len(), 2);
    assert_eq!(rep.violations[0].index, 1);
    assert_eq!(rep.violations[1].index, 2);

    let untrimmed = check_forbidden_names(&spans, &["  Debug  ".into()]).unwrap();
    assert!(untrimmed.passed);
    assert!(untrimmed.violations.is_empty());

    let exact_case = check_forbidden_names(&spans, &["Debug".into()]).unwrap();
    assert!(!exact_case.passed);
    assert_eq!(exact_case.violations.len(), 1);
    assert_eq!(exact_case.violations[0].index, 0);
}
