use super::*;

#[test]
fn test_compute_latency_stats_percentiles_and_json() {
    let samples = [1.0, 2.0, 3.0, 4.0, 5.0];
    let st = compute_latency_stats(&samples).expect("valid stats");
    assert_eq!(st.count, 5);
    assert!((st.min_ms - 1.0).abs() < 1e-9 && (st.max_ms - 5.0).abs() < 1e-9);
    assert!((st.p50_ms - 3.0).abs() < 1e-9 && (st.p90_ms - 4.6).abs() < 1e-9);
    assert!((st.p95_ms - 4.8).abs() < 1e-9 && (st.p99_ms - 4.96).abs() < 1e-9);
    assert!((st.mean_ms - 3.0).abs() < 1e-9 && (st.stddev_ms - 2.0_f64.sqrt()).abs() < 1e-9);
    assert_eq!(st.buckets.iter().map(|b| b.count).sum::<usize>(), 5);
    let j = st.to_json();
    assert!(
        j.contains("\"count\":5") && j.contains("\"p99_ms\":4.960") && j.contains("\"buckets\":[")
    );
}

#[test]
fn test_stats_constant_ascii_histogram_and_rejections() {
    let st = compute_latency_stats(&[4.0, 4.0, 4.0]).expect("constant stats");
    assert_eq!(st.buckets.len(), 1);
    assert_eq!(st.buckets[0].count, 3);
    let txt = st.to_text();
    assert!(
        txt.is_ascii()
            && txt.contains("histogram:\n")
            && txt.contains("#")
            && txt.contains("100.0%")
    );
    assert_eq!(format_ascii_histogram(&[], 12), "");
    for bad in [
        &[][..],
        &[f64::NAN],
        &[f64::INFINITY],
        &[f64::NEG_INFINITY],
        &[-0.5],
    ] {
        assert!(
            compute_latency_stats(bad).is_err(),
            "expected err for {bad:?}"
        );
    }
}

#[test]
fn test_parse_latency_samples_valid_formats_and_buckets() {
    let arr = parse_latency_samples(" [ 1.2, 3.4, 0, 1e1 ] ").expect("array");
    assert_eq!(arr, vec![1.2, 3.4, 0.0, 10.0]);
    let obj = parse_latency_samples(
        r#"{"meta":{"model":"yolo"},"samples_ms":[2.0,4.0,6.0,8.0],"ok":true}"#,
    )
    .expect("object");
    assert_eq!(obj, vec![2.0, 4.0, 6.0, 8.0]);
    let buckets = build_histogram_buckets(&[0.0, 1.0, 2.0, 3.0]).expect("buckets");
    assert_eq!(buckets.iter().map(|b| b.count).sum::<usize>(), 4);
    let custom = build_histogram_buckets_with_bins(&[0.0, 1.0, 4.0], 4).expect("custom bins");
    assert_eq!(custom.len(), 4);
    assert_eq!(custom.iter().map(|b| b.count).sum::<usize>(), 3);
    assert!(build_histogram_buckets_with_bins(&[1.0, 2.0], 0).is_err());
}

#[test]
fn test_parse_latency_samples_rejects_malformed_and_empty() {
    for bad in [
        "",
        "[]",
        "{}",
        "[1.0,]",
        "[1.0 2.0]",
        "[NaN]",
        "[-1.0]",
        "[\"1.0\"]",
        "{\"other\":[1.0]}",
        "{\"samples_ms\":[]}",
        "{\"samples_ms\":[1.0],}",
        "{\"samples_ms\":[1.0],\"samples_ms\":[2.0]}",
        "[1.0] extra",
    ] {
        assert!(
            parse_latency_samples(bad).is_err(),
            "expected err for {bad}"
        );
    }
}
