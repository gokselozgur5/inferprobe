//! Unit tests for trace filtering validation, matching, and formatting.

use super::*;

fn sample_spans() -> Vec<Span> {
    vec![
        Span::new("prep_cpu", "input", 0, 500, "cpu", 1024),
        Span::new("infer_layer0", "model", 500, 2000, "gpu:0", 8192),
        Span::new("infer_layer1", "model", 2500, 1999, "gpu:0", 8192),
        Span::new("post_infer", "output", 4499, 3500, "npu:0", 4096),
    ]
}

#[test]
fn test_filter_traces_rejects_invalid_policies() {
    let spans = sample_spans();
    for bad in [
        FilterPolicy::default(),
        FilterPolicy {
            min_duration_ms: Some(-0.01),
            name_contains: None,
        },
        FilterPolicy {
            min_duration_ms: Some(f64::NAN),
            name_contains: None,
        },
        FilterPolicy {
            min_duration_ms: Some(f64::INFINITY),
            name_contains: Some("infer".into()),
        },
        FilterPolicy {
            min_duration_ms: None,
            name_contains: Some(String::new()),
        },
    ] {
        assert!(
            filter_traces(&spans, &bad).is_err(),
            "expected err: {bad:?}"
        );
    }
}

#[test]
fn test_filter_traces_preserves_order_metadata_and_bounds() {
    let spans = sample_spans();
    let policy = FilterPolicy {
        min_duration_ms: Some(2.0),
        name_contains: Some("infer".into()),
    };
    let rep = filter_traces(&spans, &policy).unwrap();
    assert_eq!((rep.total_spans, rep.matched_spans), (4, 2));
    assert!((rep.total_duration_ms - 5.5).abs() < 1e-9);
    assert_eq!(rep.spans, vec![spans[1].clone(), spans[3].clone()]);
}

#[test]
fn test_filter_traces_single_criteria_empty_and_formatters() {
    let spans = sample_spans();
    let zero_min = filter_traces(
        &spans,
        &FilterPolicy {
            min_duration_ms: Some(0.0),
            name_contains: None,
        },
    )
    .unwrap();
    assert_eq!(zero_min.matched_spans, 4);

    let none_matched = filter_traces(
        &[],
        &FilterPolicy {
            min_duration_ms: None,
            name_contains: Some("missing".into()),
        },
    )
    .unwrap();
    assert_eq!(
        (none_matched.total_spans, none_matched.matched_spans),
        (0, 0)
    );
    assert_eq!(format_filtered_spans_json(&none_matched.spans), "[]");

    let by_name = filter_traces(
        &spans,
        &FilterPolicy {
            min_duration_ms: None,
            name_contains: Some("post".into()),
        },
    )
    .unwrap();
    let spans_json = format_filtered_spans_json(&by_name.spans);
    let parsed = crate::ndjson::parse_trace_json_or_ndjson(&spans_json).unwrap();
    assert_eq!(parsed.spans(), by_name.spans.as_slice());

    let rep_json = by_name.to_json();
    assert!(rep_json.contains("\"total_spans\":4,\"matched_spans\":1"));
    assert!(rep_json.contains("\"min_duration_ms\":null,\"name_contains\":\"post\""));
    assert!(by_name
        .to_text()
        .contains("matched=1/4, total_duration_ms=3.500"));
}

#[test]
fn test_filter_traces_zero_threshold_includes_zero_duration_spans() {
    let spans = vec![
        Span::new("zero", "s", 0, 0, "cpu", 0),
        Span::new("nonzero", "s", 10, 500, "cpu", 0),
    ];
    let rep = filter_traces(
        &spans,
        &FilterPolicy {
            min_duration_ms: Some(0.0),
            name_contains: None,
        },
    )
    .unwrap();
    assert_eq!(rep.matched_spans, 2);
}

#[test]
fn test_filter_traces_case_sensitive_and_empty_match() {
    let spans = sample_spans();
    let rep = filter_traces(
        &spans,
        &FilterPolicy {
            min_duration_ms: None,
            name_contains: Some("POST".into()),
        },
    )
    .unwrap();
    assert_eq!(rep.matched_spans, 0);
    assert_eq!(format_filtered_spans_json(&rep.spans), "[]");
}
