//! Unit tests for deterministic multi-trace merging and summary formatting.

use super::*;

fn span(
    name: &str,
    stage: &str,
    start_us: u64,
    duration_us: u64,
    device: &str,
    rss_kb: u64,
) -> Span {
    Span::new(name, stage, start_us, duration_us, device, rss_kb)
}

#[test]
fn test_merge_traces_validation_and_deterministic_sort() {
    assert!(merge_traces(&[]).is_err());
    assert!(merge_traces(&[vec![span("a", "s", 0, 100, "cpu", 10)]]).is_err());
    assert!(merge_traces(&[vec![], vec![]]).is_err());

    let t1 = vec![
        span("beta", "head", 200, 300, "gpu:0", 4096),
        span("tie", "s1", 100, 150, "cpu", 1024),
    ];
    let t2 = vec![
        span("alpha", "in", 200, 50, "cpu", 2048),
        span("tie", "s2", 100, 250, "npu:0", 8192),
    ];
    let t3 = vec![span("init", "boot", 50, 40, "cpu", 512)];
    let merged = merge_traces(&[t1, t2, t3]).expect("merge 3 traces");

    assert_eq!(merged.len(), 5);
    assert_eq!(merged[0].name, "init");
    assert_eq!(
        (merged[1].name.as_str(), merged[1].stage.as_str()),
        ("tie", "s1")
    );
    assert_eq!(
        (
            merged[2].name.as_str(),
            merged[2].stage.as_str(),
            merged[2].device.as_str()
        ),
        ("tie", "s2", "npu:0")
    );
    assert_eq!(
        (merged[3].name.as_str(), merged[4].name.as_str()),
        ("alpha", "beta")
    );
    assert_eq!((merged[4].duration_us, merged[4].rss_kb), (300, 4096));

    let one_empty = merge_traces(&[vec![], vec![span("only", "in", 5, 10, "cpu", 64)]]).unwrap();
    assert_eq!(one_empty.len(), 1);
}
