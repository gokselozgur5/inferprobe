use super::*;

fn span(name: &str, duration_us: u64, rss_kb: u64) -> Span {
    Span::new(name, "infer", 0, duration_us, "gpu:0", rss_kb)
}

#[test]
fn test_top_spans_ranking_tie_break_and_share() {
    let spans = vec![
        span("beta", 2_000, 0),
        span("alpha", 2_000, 4096),
        span("matmul", 6_000, 8192),
        span("alpha", 2_000, 1024),
    ];
    let rep = top_spans(&spans, 3).expect("ranks top 3");
    assert_eq!((rep.total_spans, rep.limit), (4, 3));
    assert!((rep.total_duration_ms - 12.0).abs() < 1e-6);
    let e = &rep.entries;
    assert_eq!(
        (e[0].rank, e[0].index, e[0].name.as_str()),
        (1, 2, "matmul")
    );
    assert!((e[0].duration_ms - 6.0).abs() < 1e-6 && (e[0].share_pct - 50.0).abs() < 1e-6);
    assert_eq!(e[0].rss_kb, Some(8192));
    assert_eq!((e[1].rank, e[1].index, e[1].name.as_str()), (2, 1, "alpha"));
    assert_eq!((e[2].rank, e[2].index, e[2].name.as_str()), (3, 3, "alpha"));
    let full = top_spans(&spans, 10).expect("limit above len");
    assert_eq!(full.entries.len(), 4);
    assert_eq!(full.entries[3].name, "beta");
    assert_eq!(full.entries[3].rss_kb, None);
}

#[test]
fn test_top_spans_zero_duration_and_rejections() {
    let zero = vec![span("b", 0, 0), span("a", 0, 0)];
    let rep = top_spans(&zero, 2).expect("zero durations valid");
    assert_eq!(rep.entries[0].name, "a");
    assert_eq!(rep.entries[0].share_pct, 0.0);
    assert!(top_spans(&[], 5).is_err());
    assert!(top_spans(&zero, 0).is_err());
}
