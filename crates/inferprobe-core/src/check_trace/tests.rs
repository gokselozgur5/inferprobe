use super::*;

fn span(name: &str, dur_us: u64, rss_kb: u64) -> Span {
    Span::new(name, "stage", 0, dur_us, "gpu:0", rss_kb)
}

#[test]
fn test_check_trace_outliers_pass_and_validation() {
    let spans = vec![span("ok", 5_000, 32 * 1024)];
    let exact = check_trace_outliers(&spans, Some(5.0), Some(32.0)).unwrap();
    assert!(exact.passed && exact.violations.is_empty() && exact.total_spans == 1);
    assert!(
        check_trace_outliers(&[span("z", 0, 0)], Some(0.0), Some(0.0))
            .unwrap()
            .passed
    );

    for bad in [
        check_trace_outliers(&[], Some(5.0), None),
        check_trace_outliers(&spans, None, None),
        check_trace_outliers(&spans, Some(-0.1), None),
        check_trace_outliers(&spans, None, Some(-1.0)),
        check_trace_outliers(&spans, Some(f64::NAN), None),
        check_trace_outliers(&spans, None, Some(f64::INFINITY)),
    ] {
        assert!(bad.is_err());
    }
}

#[test]
fn test_check_trace_outliers_collects_all_violations() {
    let spans = vec![
        span("ok", 2_000, 16 * 1024),
        span("slow", 6_500, 16 * 1024),
        span("heavy", 2_000, 48 * 1024),
        span("both", 8_000, 64 * 1024),
    ];
    let rep = check_trace_outliers(&spans, Some(5.0), Some(32.0)).unwrap();
    assert!(!rep.passed && rep.total_spans == 4 && rep.violations.len() == 3);
    assert_eq!(
        (rep.violations[0].index, rep.violations[0].name.as_str()),
        (1, "slow")
    );
    assert_eq!(
        (rep.violations[1].index, rep.violations[1].name.as_str()),
        (2, "heavy")
    );
    assert_eq!(
        (rep.violations[2].index, rep.violations[2].name.as_str()),
        (3, "both")
    );
    assert_eq!(rep.violations[0].reasons.len(), 1);
    assert_eq!(rep.violations[2].reasons.len(), 2);
}

#[test]
fn test_trace_check_report_json_and_text_formatting() {
    let ok = check_trace_outliers(&[span("ok", 1_000, 1024)], Some(2.0), None).unwrap();
    let ok_json = ok.to_json();
    assert!(ok_json.contains("\"passed\":true,\"total_spans\":1,\"violation_count\":0"));
    assert!(ok_json.contains("\"max_span_ms\":2.000,\"max_rss_mb\":null,\"violations\":[]"));
    assert!(ok.to_text().contains("STATUS: PASSED (0/1 spans violated)"));

    let bad_spans = vec![span("op\"q", 3_500, 2048), span("fine", 1_000, 1024)];
    let fail = check_trace_outliers(&bad_spans, Some(2.0), Some(1.5)).unwrap();
    let json = fail.to_json();
    assert!(json.contains("\"passed\":false,\"total_spans\":2,\"violation_count\":1"));
    assert!(json.contains("\"name\":\"op\\\"q\""));
    assert!(json.contains("\"duration_ms\":3.500,\"rss_kb\":2048"));
    let text = fail.to_text();
    assert!(
        text.contains("[FAIL] #0 op\"q [stage=stage, device=gpu:0, duration=3.500ms, rss=2048kb]")
    );
    assert!(text.contains("duration_ms 3.500ms > 2.000ms; rss_mb 2.000MB > 1.500MB"));
    assert!(text.contains("STATUS: FAILED (1/2 spans violated)"));
}
