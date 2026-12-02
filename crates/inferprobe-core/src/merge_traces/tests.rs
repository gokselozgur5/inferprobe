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

#[test]
fn test_merge_traces_formatters_and_round_trip() {
    let spans = merge_traces(&[
        vec![span("prep", "in", 10, 1500, "cpu", 2048)],
        vec![span("infer", "gpu", 1510, 2500, "gpu:0", 8192)],
    ])
    .unwrap();
    let json_arr = format_merged_spans_json(&spans);
    assert!(json_arr.starts_with('[') && json_arr.ends_with(']'));
    assert!(json_arr.contains("\"duration_us\":2500,\"device\":\"gpu:0\",\"rss_kb\":8192"));

    let parsed = crate::ndjson::parse_trace_json_or_ndjson(&json_arr).expect("round-trip array");
    assert_eq!(parsed.spans(), spans.as_slice());

    let rep = summarize_merged_traces(2, &spans, Some("out.json"));
    let rep_json = rep.to_json();
    assert!(rep_json.contains("\"input_traces\":2,\"total_spans\":2"));
    assert!(rep_json.contains("\"total_duration_ms\":4.000,\"peak_rss_kb\":8192"));
    assert!(rep_json.contains("\"min_start_us\":10,\"max_end_us\":4010,\"out_file\":\"out.json\""));

    let text = rep.to_text();
    assert!(text.contains("inferprobe merge-traces (inputs=2, spans=2, total_duration_ms=4.000, peak_rss_kb=8192, out=out.json)"));
    assert!(text.contains("TIME WINDOW: 10us..4010us (2 spans merged)"));
}
