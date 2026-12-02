//! Unit tests for folded-stack flamegraph span export.

use super::*;

#[test]
fn test_spans_to_folded_rejects_empty_and_sorts_totals() {
    let err = spans_to_folded(&[]).unwrap_err();
    assert!(err.contains("no spans"));

    let spans = vec![
        Span::new("beta", "s", 0, 250, "cpu", 10),
        Span::new("alpha", "s", 250, 100, "gpu", 20),
        Span::new("beta", "s", 350, 750, "cpu", 10),
        Span::new("zero", "s", 1100, 0, "cpu", 0),
        Span::new("huge", "s", 0, u64::MAX, "gpu", 0),
        Span::new("huge", "s", 0, 5, "gpu", 0),
    ];
    let folded = crate::spans_to_folded(&spans).unwrap();
    let expected_huge = u128::from(u64::MAX) + 5;
    assert_eq!(
        folded,
        format!("alpha 100\nbeta 1000\nhuge {expected_huge}\nzero 0\n")
    );
}

#[test]
fn test_spans_to_folded_sanitizes_and_merges_whitespace() {
    let spans = vec![
        Span::new("prep stage", "in", 0, 100, "cpu", 10),
        Span::new("prep\nstage", "in", 100, 200, "cpu", 10),
        Span::new("prep\tstage", "in", 300, 50, "cpu", 10),
        Span::new("prep_stage", "in", 350, 150, "cpu", 10),
        Span::new("a\r\nb", "out", 500, 40, "cpu", 10),
    ];
    assert_eq!(
        spans_to_folded(&spans).unwrap(),
        "a__b 40\nprep_stage 500\n"
    );
}
