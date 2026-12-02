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
