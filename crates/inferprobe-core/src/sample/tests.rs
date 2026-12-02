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
