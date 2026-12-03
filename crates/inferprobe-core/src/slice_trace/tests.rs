//! Unit tests for trace slicing validation, windowing, and formatting.

use super::*;

fn sample_spans() -> Vec<Span> {
    vec![
        Span::new("prep_cpu", "input", 0, 500, "cpu", 1024),
        Span::new("infer_layer0", "model", 500, 2000, "gpu:0", 8192),
        Span::new("infer_layer1", "model", 2500, 1500, "gpu:0", 8192),
        Span::new("post_infer", "output", 4000, 1000, "npu:0", 4096),
    ]
}

#[test]
fn test_slice_trace_rejects_invalid_policies_and_empty_spans() {
    let spans = sample_spans();
    assert!(slice_trace(&spans, &SlicePolicy::default()).is_err());
    let inverted = SlicePolicy {
        start_us: Some(2000),
        end_us: Some(1999),
    };
    assert!(slice_trace(&spans, &inverted).is_err());
    let valid = SlicePolicy {
        start_us: Some(0),
        end_us: Some(5000),
    };
    assert!(slice_trace(&[], &valid).is_err());
}

#[test]
fn test_slice_trace_inclusive_bounds_preserves_order_and_metadata() {
    let spans = sample_spans();
    let policy = SlicePolicy {
        start_us: Some(500),
        end_us: Some(2500),
    };
    let rep = slice_trace(&spans, &policy).unwrap();
    assert_eq!((rep.total_spans, rep.matched_spans), (4, 2));
    assert!((rep.total_duration_ms - 3.5).abs() < 1e-9);
    assert_eq!(rep.spans, vec![spans[1].clone(), spans[2].clone()]);
}

#[test]
fn test_slice_trace_one_sided_bounds_zero_matches_and_formatters() {
    let mut spans = sample_spans();
    spans.push(Span::new("max_ts", "tail", u64::MAX, 100, "cpu", 512));

    let from_start = slice_trace(
        &spans,
        &SlicePolicy {
            start_us: Some(4000),
            end_us: None,
        },
    )
    .unwrap();
    assert_eq!(from_start.matched_spans, 2);
    assert_eq!(from_start.spans[1].start_us, u64::MAX);

    let to_end = slice_trace(
        &spans,
        &SlicePolicy {
            start_us: None,
            end_us: Some(500),
        },
    )
    .unwrap();
    assert_eq!(to_end.matched_spans, 2);

    let point = slice_trace(
        &spans,
        &SlicePolicy {
            start_us: Some(2500),
            end_us: Some(2500),
        },
    )
    .unwrap();
    assert_eq!(point.spans, vec![spans[2].clone()]);

    let empty = slice_trace(
        &spans,
        &SlicePolicy {
            start_us: Some(9000),
            end_us: Some(9500),
        },
    )
    .unwrap();
    assert_eq!((empty.total_spans, empty.matched_spans), (5, 0));
    assert_eq!(format_sliced_spans_json(&empty.spans), "[]");

    let arr = format_sliced_spans_json(&point.spans);
    assert_eq!(
        crate::ndjson::parse_trace_json_or_ndjson(&arr)
            .unwrap()
            .spans(),
        point.spans.as_slice()
    );
    assert!(from_start
        .to_json()
        .contains("\"start_us\":4000,\"end_us\":null"));
    assert!(to_end
        .to_text()
        .contains("matched=2/5, window=0us..500us, total_duration_ms=2.500"));
}

#[test]
fn test_slice_trace_zero_start_and_zero_duration_spans() {
    let spans = vec![
        Span::new("z0", "cat", 0, 0, "cpu", 0),
        Span::new("z1", "cat", 100, 0, "cpu", 0),
    ];
    let rep = slice_trace(
        &spans,
        &SlicePolicy {
            start_us: Some(0),
            end_us: Some(0),
        },
    )
    .unwrap();
    assert_eq!((rep.total_spans, rep.matched_spans), (2, 1));
    assert_eq!(rep.total_duration_ms, 0.0);
    assert_eq!(rep.spans[0].name, "z0");
}

#[test]
fn test_slice_trace_empty_match_json_and_text_formatting() {
    let spans = sample_spans();
    let rep = slice_trace(
        &spans,
        &SlicePolicy {
            start_us: Some(10000),
            end_us: Some(20000),
        },
    )
    .unwrap();
    assert_eq!(rep.matched_spans, 0);
    assert!(rep.to_json().contains("\"matched_spans\":0"));
    assert!(rep.to_text().contains("matched=0/4"));
}
