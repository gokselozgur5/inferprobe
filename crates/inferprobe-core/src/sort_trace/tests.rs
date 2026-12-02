use super::*;

fn s(name: &str, stage: &str, start_us: u64, duration_us: u64) -> Span {
    Span::new(name, stage, start_us, duration_us, "cpu", 1024)
}

#[test]
fn test_sort_spans_empty_and_already_sorted() {
    assert!(sort_spans(&[]).is_err());

    let sorted = [s("a", "in", 0, 100), s("b", "gpu", 100, 200)];
    let rep = sort_spans(&sorted).unwrap();
    assert_eq!((rep.total_spans, rep.reordered_count), (2, 0));
    assert!(rep.was_already_sorted);
    assert_eq!(rep.spans, sorted);
}

#[test]
fn test_sort_spans_tie_breakers_and_stability() {
    let spans = [
        s("init", "prep", 0, 10),
        s("late", "out", 300, 50),
        s("b", "mid", 100, 200),
        s("a", "s1", 100, 200),
        s("a", "s2", 100, 200),
        s("short", "in", 100, 50),
    ];
    let rep = sort_spans(&spans).unwrap();
    assert_eq!((rep.total_spans, rep.reordered_count), (6, 5));
    assert!(!rep.was_already_sorted);
    assert_eq!(
        rep.spans
            .iter()
            .map(|x| (x.name.as_str(), x.stage.as_str()))
            .collect::<Vec<_>>(),
        vec![
            ("init", "prep"),
            ("short", "in"),
            ("a", "s1"),
            ("a", "s2"),
            ("b", "mid"),
            ("late", "out"),
        ]
    );
}
