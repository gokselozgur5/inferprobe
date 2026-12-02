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
