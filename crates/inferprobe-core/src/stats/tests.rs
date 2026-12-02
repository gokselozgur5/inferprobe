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
