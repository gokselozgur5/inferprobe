use super::*;

fn span(name: &str, start_us: u64, rss_kb: u64) -> Span {
    Span::new(name, "stage", start_us, 1_000, "gpu:0", rss_kb)
}

#[test]
fn test_analyze_memory_growth_validation_and_ordering() {
    let valid = [span("a", 0, 1024)];
    assert!(analyze_memory_growth(&valid, None, None).is_err());
    assert!(analyze_memory_growth(&[], Some(2048), None).is_err());
    assert!(analyze_memory_growth(&[span("z", 0, 0)], Some(2048), None).is_err());

    let spans = vec![
        span("zero_head", 0, 0),
        span("late", 300, 14 * 1024),
        span("mid_spike", 200, 40 * 1024),
        span("init", 100, 10 * 1024),
        span("zero_tail", 400, 0),
    ];
    let rep = analyze_memory_growth(&spans, Some(40 * 1024), Some(4 * 1024)).unwrap();
    assert!(rep.passed && rep.total_spans == 5 && rep.measured_spans == 3);
    assert_eq!(rep.initial_rss_kb, 10 * 1024);
    assert_eq!(rep.peak_rss_kb, 40 * 1024);
    assert_eq!(rep.final_rss_kb, 14 * 1024);
    assert_eq!(rep.growth_kb, 4 * 1024);
    assert!(rep.violations.is_empty());
}

#[test]
fn test_analyze_memory_growth_breaches_and_saturating_sub() {
    let shrinking = vec![span("hi", 0, 20 * 1024), span("lo", 10, 12 * 1024)];
    let ok = analyze_memory_growth(&shrinking, None, Some(0)).unwrap();
    assert!(ok.passed && ok.growth_kb == 0 && ok.peak_rss_kb == 20 * 1024);

    let leaking = vec![
        span("s1", 0, 10 * 1024),
        span("s2", 10, 50 * 1024),
        span("s3", 20, 25 * 1024),
    ];
    let breach = analyze_memory_growth(&leaking, Some(32 * 1024), Some(8 * 1024)).unwrap();
    assert!(!breach.passed && breach.violations.len() == 2);
    assert!(breach.violations[0].contains("peak_rss_kb 51200KB > 32768KB"));
    assert!(breach.violations[1].contains("growth_kb 15360KB > 8192KB"));
}

#[test]
fn test_memory_check_report_json_and_text_formatting() {
    let ok = analyze_memory_growth(&[span("a", 0, 2048)], Some(4096), None).unwrap();
    let ok_json = ok.to_json();
    assert!(ok_json.contains("\"passed\":true,\"total_spans\":1,\"measured_spans\":1"));
    assert!(ok_json.contains("\"initial_rss_kb\":2048,\"peak_rss_kb\":2048,\"final_rss_kb\":2048,\"growth_kb\":0,\"max_rss_kb\":4096,\"max_growth_kb\":null,\"violations\":[]"));
    let ok_text = ok.to_text();
    assert!(ok_text.contains("inferprobe check-memory (spans=1, measured=1)"));
    assert!(ok_text.contains("initial=2048KB (2.000MB)"));
    assert!(ok_text.contains("STATUS: PASSED (0 violations)"));

    let bad = analyze_memory_growth(
        &[span("s0", 0, 1024), span("s1", 10, 5120)],
        None,
        Some(1024),
    )
    .unwrap();
    assert!(bad
        .to_json()
        .contains("\"passed\":false,\"total_spans\":2,\"measured_spans\":2"));
    assert!(bad
        .to_json()
        .contains("\"violations\":[\"growth_kb 4096KB > 1024KB\"]"));
    let bad_text = bad.to_text();
    assert!(bad_text.contains("[FAIL] growth_kb 4096KB > 1024KB"));
    assert!(bad_text.contains("STATUS: FAILED (1 violations)"));
}

#[test]
fn test_analyze_memory_growth_exact_boundaries_and_single_span() {
    let single = vec![span("only", 50, 8192)];
    let rep_single = analyze_memory_growth(&single, Some(8192), Some(0)).unwrap();
    assert!(rep_single.passed);
    assert_eq!(rep_single.growth_kb, 0);
    assert_eq!(rep_single.peak_rss_kb, 8192);
    assert!(rep_single.violations.is_empty());

    let exact_pair = vec![span("s1", 10, 4096), span("s2", 20, 6144)];
    let rep_exact = analyze_memory_growth(&exact_pair, Some(6144), Some(2048)).unwrap();
    assert!(rep_exact.passed);
    assert_eq!(rep_exact.growth_kb, 2048);
    assert!(rep_exact.violations.is_empty());
}
