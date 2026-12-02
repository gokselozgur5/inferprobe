//! Unit tests for span prefix validation, rewriting, and formatting.

use super::*;

fn sample_spans() -> Vec<Span> {
    vec![
        Span::new("v1_prep", "input", 0, 500, "cpu", 1024),
        Span::new("v1_infer_layer0", "model", 500, 2000, "gpu:0", 8192),
        Span::new("post_v1_tail", "output", 2500, 1000, "npu:0", 4096),
    ]
}

#[test]
fn test_rename_span_prefixes_rejects_empty_and_invalid_inputs() {
    let spans = sample_spans();
    assert!(rename_span_prefixes(&[], "v1_", "v2_").is_err());
    for bad_from in ["", " ", "\t", "v1_\n", "v1_\0"] {
        assert!(rename_span_prefixes(&spans, bad_from, "v2_").is_err());
    }
    for bad_to in [" ", "\t", "v2_\r", "v2_\0"] {
        assert!(rename_span_prefixes(&spans, "v1_", bad_to).is_err());
    }
    let exact = [Span::new("v1_", "input", 0, 100, "cpu", 512)];
    assert!(rename_span_prefixes(&exact, "v1_", "").is_err());
}

#[test]
fn test_rename_span_prefixes_rewrites_only_matching_prefixes_in_order() {
    let spans = sample_spans();
    let rep = rename_span_prefixes(&spans, "v1_", "v2_").unwrap();
    assert_eq!(
        (rep.total_spans, rep.renamed_count, rep.unchanged_count),
        (3, 2, 1)
    );
    assert_eq!(rep.spans[0].name, "v2_prep");
    assert_eq!(
        rep.spans[1],
        Span::new("v2_infer_layer0", "model", 500, 2000, "gpu:0", 8192)
    );
    assert_eq!(rep.spans[2], spans[2]);
}
