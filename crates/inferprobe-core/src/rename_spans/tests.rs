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

#[test]
fn test_rename_span_prefixes_strip_noop_zero_match_and_formatters() {
    let spans = sample_spans();
    let stripped = rename_span_prefixes(&spans, "v1_", "").unwrap();
    assert_eq!((stripped.renamed_count, stripped.unchanged_count), (2, 1));
    assert_eq!(stripped.spans[0].name, "prep");
    assert_eq!(stripped.spans[1].name, "infer_layer0");

    let zero = rename_span_prefixes(&spans, "none_", "v2_").unwrap();
    assert_eq!((zero.renamed_count, zero.unchanged_count), (0, 3));
    assert_eq!(zero.spans, spans);

    let same = rename_span_prefixes(&spans, "v1_", "v1_").unwrap();
    assert_eq!((same.renamed_count, same.unchanged_count), (0, 3));

    let arr = format_renamed_spans_json(&stripped.spans);
    assert_eq!(
        crate::ndjson::parse_trace_json_or_ndjson(&arr)
            .unwrap()
            .spans(),
        stripped.spans.as_slice()
    );
    assert!(stripped
        .to_json()
        .contains("\"total_spans\":3,\"renamed_count\":2,\"unchanged_count\":1,\"from_prefix\":\"v1_\",\"to_prefix\":\"\""));
    let text = stripped.to_text();
    assert!(
        text.contains("inferprobe rename-spans (renamed=2/3, unchanged=1, from=\"v1_\", to=\"\")")
    );
    assert!(
        text.contains("#1 prep [stage=input, device=cpu, start=0us, duration=0.500ms, rss=1024kb]")
    );
}

#[test]
fn test_rename_spans_no_match_leaves_all_unchanged() {
    let spans = vec![
        Span::new("alpha", "s", 0, 10, "cpu", 0),
        Span::new("beta", "s", 10, 10, "cpu", 0),
    ];
    let rep = rename_span_prefixes(&spans, "gamma_", "delta_").unwrap();
    assert_eq!((rep.renamed_count, rep.unchanged_count), (0, 2));
    assert_eq!(rep.spans[0].name, "alpha");
    assert_eq!(rep.spans[1].name, "beta");
}

#[test]
fn test_rename_spans_exact_prefix_match_replaces_entire_name() {
    let spans = vec![Span::new("old", "s", 0, 10, "cpu", 0)];
    let rep = rename_span_prefixes(&spans, "old", "new_name").unwrap();
    assert_eq!(rep.renamed_count, 1);
    assert_eq!(rep.spans[0].name, "new_name");
}
