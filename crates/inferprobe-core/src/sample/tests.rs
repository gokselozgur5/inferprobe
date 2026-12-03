//! Unit tests for trace downsampling validation, selection, and formatting.

use super::*;

fn fixture_spans() -> Vec<Span> {
    vec![
        Span::new("prep", "input", 0, 500, "cpu", 1024),
        Span::new("layer0", "model", 500, 1500, "gpu:0", 4096),
        Span::new("layer1", "model", 2000, 2500, "gpu:0", 8192),
        Span::new("layer2", "model", 4500, 1000, "npu:0", 6144),
        Span::new("post", "output", 5500, 500, "cpu", 2048),
    ]
}

#[test]
fn test_sample_spans_validation_and_selection() {
    let spans = fixture_spans();
    assert!(sample_spans(&[], 1).is_err());
    assert!(sample_spans(&spans, 0).is_err());

    let every_one = sample_spans(&spans, 1).unwrap();
    assert_eq!(
        (
            every_one.total_spans,
            every_one.sampled_spans,
            every_one.every
        ),
        (5, 5, 1)
    );
    assert!((every_one.total_duration_ms - 6.0).abs() < 1e-9);
    assert_eq!(every_one.spans, spans);

    let every_two = sample_spans(&spans, 2).unwrap();
    assert_eq!(
        (
            every_two.total_spans,
            every_two.sampled_spans,
            every_two.every
        ),
        (5, 3, 2)
    );
    assert!((every_two.total_duration_ms - 3.5).abs() < 1e-9);
    assert_eq!(
        every_two.spans,
        vec![spans[0].clone(), spans[2].clone(), spans[4].clone()]
    );

    let beyond_len = sample_spans(&spans, 10).unwrap();
    assert_eq!(
        (
            beyond_len.total_spans,
            beyond_len.sampled_spans,
            beyond_len.every
        ),
        (5, 1, 10)
    );
    assert_eq!(beyond_len.spans, vec![spans[0].clone()]);
}

#[test]
fn test_sample_report_json_and_text_formatting() {
    let spans = vec![
        Span::new("op\"1", "s\\0", 10, 1_500, "gpu:0", 4096),
        Span::new("skip", "mid", 1510, 500, "cpu", 1024),
        Span::new("tail", "out", 2010, 2_500, "npu:0", 2048),
    ];
    let rep = sample_spans(&spans, 2).unwrap();
    let arr = format_sampled_spans_json(&rep.spans);
    assert_eq!(
        crate::ndjson::parse_trace_json_or_ndjson(&arr)
            .unwrap()
            .spans(),
        rep.spans.as_slice()
    );
    let json = rep.to_json();
    assert!(json.starts_with(
        "{\"total_spans\":3,\"sampled_spans\":2,\"every\":2,\"total_duration_ms\":4.000,\"spans\":["
    ));
    assert!(json.contains("\"name\":\"op\\\"1\",\"stage\":\"s\\\\0\""));
    let text = rep.to_text();
    assert!(text.contains("inferprobe sample (sampled=2/3, every=2, total_duration_ms=4.000)"));
    assert!(text.contains(
        "  #1 op\"1 [stage=s\\0, device=gpu:0, start=10us, duration=1.500ms, rss=4096kb]"
    ));
    assert!(text.contains(
        "  #2 tail [stage=out, device=npu:0, start=2010us, duration=2.500ms, rss=2048kb]"
    ));
}

#[test]
fn test_sample_spans_every_one_preserves_all() {
    let spans = vec![
        Span::new("a", "s", 0, 100, "cpu", 0),
        Span::new("b", "s", 100, 200, "cpu", 0),
    ];
    let rep = sample_spans(&spans, 1).unwrap();
    assert_eq!((rep.total_spans, rep.sampled_spans), (2, 2));
    assert_eq!(rep.spans, spans);
}

#[test]
fn test_sample_spans_stride_larger_than_len_keeps_first() {
    let spans = vec![
        Span::new("first", "s", 0, 100, "cpu", 0),
        Span::new("second", "s", 100, 200, "cpu", 0),
    ];
    let rep = sample_spans(&spans, 10).unwrap();
    assert_eq!((rep.total_spans, rep.sampled_spans), (2, 1));
    assert_eq!(rep.spans[0].name, "first");
}
