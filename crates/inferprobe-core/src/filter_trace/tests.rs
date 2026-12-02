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
