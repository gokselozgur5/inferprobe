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

#[test]
fn test_sort_trace_report_json_and_text_formatting() {
    let spans = [
        Span::new("post\"1", "out\\0", 500, 1_500, "gpu:0", 4096),
        Span::new("prep", "in", 10, 500, "cpu", 1024),
    ];
    let rep = sort_spans(&spans).unwrap();
    let arr = format_sorted_spans_json(&rep.spans);
    assert_eq!(
        crate::ndjson::parse_trace_json_or_ndjson(&arr)
            .unwrap()
            .spans(),
        rep.spans.as_slice()
    );
    let json = rep.to_json();
    assert!(json.starts_with(
        "{\"total_spans\":2,\"reordered_count\":2,\"was_already_sorted\":false,\"spans\":["
    ));
    assert!(json.contains("\"name\":\"post\\\"1\",\"stage\":\"out\\\\0\""));
    let text = rep.to_text();
    assert!(text.contains("inferprobe sort-trace (spans=2, reordered=2, already_sorted=false)"));
    assert!(
        text.contains("  #1 prep [stage=in, device=cpu, start=10us, duration=0.500ms, rss=1024kb]")
    );
    assert!(text.contains(
        "  #2 post\"1 [stage=out\\0, device=gpu:0, start=500us, duration=1.500ms, rss=4096kb]"
    ));
}

#[test]
fn test_sort_trace_single_span_is_already_sorted() {
    let spans = vec![Span::new("only", "s", 100, 50, "cpu", 0)];
    let rep = sort_spans(&spans).unwrap();
    assert_eq!(rep.total_spans, 1);
    assert_eq!(rep.reordered_count, 0);
    assert!(rep.was_already_sorted);
}

#[test]
fn test_sort_trace_equal_timestamps_preserve_relative_order() {
    let spans = vec![
        Span::new("first", "s", 500, 10, "cpu", 0),
        Span::new("second", "s", 500, 20, "cpu", 0),
        Span::new("third", "s", 500, 5, "cpu", 0),
    ];
    let rep = sort_spans(&spans).unwrap();
    let names: Vec<&str> = rep.spans.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, vec!["third", "first", "second"]);
    assert!(!rep.was_already_sorted);
}
