use super::*;

fn span(name: &str, start_us: u64, duration_us: u64) -> Span {
    Span::new(name, "infer", start_us, duration_us, "gpu:0", 0)
}

#[test]
fn test_find_idle_gaps_merge_sort_tie_break_and_limit() {
    let spans = vec![
        span("late", 10_000, 1_000),
        span("mid", 5_000, 2_000),
        span("overlap_a", 0, 1_500),
        span("overlap_b", 1_000, 1_500),
        span("touch_c", 2_500, 500),
        span("last", 13_000, 500),
    ];
    let rep = find_idle_gaps(&spans, 0.0, 2).unwrap();
    assert_eq!(
        (rep.total_spans, rep.gap_count, rep.total_idle_ms),
        (6, 3, 7.0)
    );
    assert_eq!(
        rep.gaps,
        vec![
            IdleGap {
                rank: 1,
                start_us: 7_000,
                end_us: 10_000,
                gap_ms: 3.0
            },
            IdleGap {
                rank: 2,
                start_us: 3_000,
                end_us: 5_000,
                gap_ms: 2.0
            },
        ]
    );

    let full = find_idle_gaps(&spans, 2.0, 10).unwrap();
    assert_eq!(full.gap_count, 3);
    assert_eq!(full.gaps[2].start_us, 11_000);

    let filtered = find_idle_gaps(&spans, 2.001, 10).unwrap();
    assert_eq!((filtered.gap_count, filtered.total_idle_ms), (1, 3.0));
}
