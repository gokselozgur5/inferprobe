use super::*;

fn sp(name: &str, dur_us: u64) -> Span {
    Span::new(name, "stage", 0, dur_us, "gpu:0", 1024)
}

#[test]
fn test_span_histogram_rejects_invalid_inputs() {
    let sample = [sp("infer", 1_000)];
    assert!(span_histogram(&[], "infer", 5).is_err());
    assert!(span_histogram(&sample, "", 5).is_err());
    assert!(span_histogram(&sample, "   ", 5).is_err());
    assert!(span_histogram(&sample, "infer", 0).is_err());
    assert!(span_histogram(&sample, "missing", 5).is_err());
}

#[test]
fn test_span_histogram_filters_and_computes_percentiles_and_bins() {
    let spans = [
        sp("prep", 9_000),
        sp("infer", 1_000),
        sp("infer", 2_000),
        sp("infer", 3_000),
        sp("infer", 4_000),
        sp("infer", 5_000),
        sp("post", 12_000),
    ];
    let rep = span_histogram(&spans, "infer", 4).expect("valid histogram");
    assert_eq!(
        (rep.name.as_str(), rep.count, rep.buckets.len()),
        ("infer", 5, 4)
    );
    assert!((rep.min_ms - 1.0).abs() < 1e-9 && (rep.max_ms - 5.0).abs() < 1e-9);
    assert!((rep.p50_ms - 3.0).abs() < 1e-9 && (rep.p95_ms - 4.8).abs() < 1e-9);
    assert!((rep.p99_ms - 4.96).abs() < 1e-9);
    assert_eq!(rep.buckets.iter().map(|b| b.count).sum::<usize>(), 5);

    let flat = span_histogram(&[sp("eq", 4_000), sp("eq", 4_000)], "eq", 6).expect("flat");
    assert_eq!(flat.buckets.len(), 1);
    assert_eq!(flat.buckets[0].count, 2);
}
