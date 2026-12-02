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

#[test]
fn test_find_idle_gaps_validation_edge_cases_and_formatters() {
    assert!(find_idle_gaps(&[], 0.0, 5).is_err());
    assert!(find_idle_gaps(&[span("a", 0, 10)], -0.1, 5).is_err());
    assert!(find_idle_gaps(&[span("a", 0, 10)], f64::NAN, 5).is_err());
    assert!(find_idle_gaps(&[span("a", 0, 10)], f64::INFINITY, 5).is_err());
    assert!(find_idle_gaps(&[span("a", 0, 10)], f64::NEG_INFINITY, 5).is_err());
    assert!(find_idle_gaps(&[span("a", 0, 10)], 0.0, 0).is_err());

    let contiguous = find_idle_gaps(&[span("a", 0, 100), span("b", 100, 100)], -0.0, 5).unwrap();
    assert_eq!((contiguous.gap_count, contiguous.total_idle_ms), (0, 0.0));
    assert_eq!(
        contiguous.to_json(),
        "{\"total_spans\":2,\"min_gap_ms\":0.000,\"limit\":5,\"gap_count\":0,\"total_idle_ms\":0.000,\"gaps\":[]}"
    );
    assert!(contiguous.to_text().contains(
        "inferprobe gaps (showing 0/0 gaps, spans=2, min_gap_ms=0.000ms, total_idle=0.000ms)"
    ));

    let sat = find_idle_gaps(
        &[
            span("z", 100, 0),
            span("edge", u64::MAX - 10, 500),
            span("p", 0, 50),
        ],
        0.0,
        10,
    )
    .unwrap();
    assert_eq!(sat.gap_count, 2);
    assert_eq!(
        sat.gaps[1],
        IdleGap {
            rank: 2,
            start_us: 50,
            end_us: 100,
            gap_ms: 0.05
        }
    );

    let rep = find_idle_gaps(&[span("a", 0, 500), span("b", 2_000, 500)], 1.0, 5).unwrap();
    assert!(rep.to_json().contains(
        "\"gap_count\":1,\"total_idle_ms\":1.500,\"gaps\":[{\"rank\":1,\"start_us\":500,\"end_us\":2000,\"gap_ms\":1.500}]"
    ));
    assert!(rep.to_text().contains("#1      1.500ms [500..2000us]"));
}
