use super::*;

fn span(name: &str, duration_us: u64) -> Span {
    Span::new(name, "infer", 0, duration_us, "gpu:0", 0)
}

#[test]
fn test_diff_traces_aggregation_ranking_and_tie_break() {
    let base = vec![
        span("matmul", 2_000),
        span("matmul", 4_000),
        span("beta", 3_000),
        span("alpha", 5_000),
    ];
    let cand = vec![
        span("matmul", 9_000),
        span("beta", 5_000),
        span("alpha", 3_000),
        span("post", 1_000),
    ];
    let rep = diff_traces(&base, &cand, 3).expect("diffs top 3");
    assert_eq!(
        (
            rep.baseline_spans,
            rep.candidate_spans,
            rep.unique_span_names,
            rep.limit
        ),
        (4, 4, 4, 3)
    );
    assert!(
        (rep.baseline_total_ms - 14.0).abs() < 1e-6 && (rep.candidate_total_ms - 18.0).abs() < 1e-6
    );
    assert!((rep.total_delta_ms - 4.0).abs() < 1e-6);
    let e = &rep.entries;
    assert_eq!(
        (
            e[0].rank,
            e[0].name.as_str(),
            e[0].baseline_count,
            e[0].candidate_count
        ),
        (1, "matmul", 2, 1)
    );
    assert!((e[0].delta_ms - 3.0).abs() < 1e-6 && (e[0].delta_pct.unwrap() - 50.0).abs() < 1e-6);
    assert_eq!((e[1].rank, e[1].name.as_str()), (2, "alpha"));
    assert!(
        (e[1].delta_ms - (-2.0)).abs() < 1e-6 && (e[1].delta_pct.unwrap() - (-40.0)).abs() < 1e-6
    );
    assert_eq!((e[2].rank, e[2].name.as_str()), (3, "beta"));
    assert!((e[2].delta_ms - 2.0).abs() < 1e-6);
}

#[test]
fn test_diff_traces_zero_baseline_and_validation() {
    let base = vec![span("z", 0), span("gone", 2_000)];
    let cand = vec![span("z", 0), span("new_op", 4_000)];
    let rep = diff_traces(&base, &cand, 10).expect("valid zero baseline");
    assert_eq!(rep.entries[0].name, "new_op");
    assert_eq!(rep.entries[0].delta_pct, None);
    assert_eq!(rep.entries[1].name, "gone");
    assert!((rep.entries[1].delta_pct.unwrap() - (-100.0)).abs() < 1e-6);
    assert_eq!(
        (rep.entries[2].name.as_str(), rep.entries[2].delta_pct),
        ("z", None)
    );
    assert!(diff_traces(&[], &cand, 5).is_err());
    assert!(diff_traces(&base, &[], 5).is_err());
    assert!(diff_traces(&base, &cand, 0).is_err());
}

#[test]
fn test_diff_traces_report_json_and_text_formatting() {
    let base = vec![span("op\"a\"", 2_000)];
    let cand = vec![span("op\"a\"", 5_000), span("extra", 1_000)];
    let rep = diff_traces(&base, &cand, 5).expect("formats report");
    let json = rep.to_json();
    assert!(json.contains(
        "\"baseline_spans\":1,\"candidate_spans\":2,\"unique_span_names\":2,\"limit\":5"
    ));
    assert!(json.contains("\"baseline_total_ms\":2.000,\"candidate_total_ms\":6.000,\"total_delta_ms\":4.000,\"total_delta_pct\":200.00"));
    assert!(json.contains("\"rank\":1,\"name\":\"op\\\"a\\\"\",\"baseline_ms\":2.000,\"candidate_ms\":5.000,\"delta_ms\":3.000,\"delta_pct\":150.00"));
    assert!(json.contains("\"rank\":2,\"name\":\"extra\",\"baseline_ms\":0.000,\"candidate_ms\":1.000,\"delta_ms\":1.000,\"delta_pct\":null"));

    let text = rep.to_text();
    assert!(text.contains("inferprobe diff-traces (showing 2/2 span names, baseline=2.000ms [1 spans] -> candidate=6.000ms [2 spans], delta=+4.000ms (+200.00%))"));
    assert!(
        text.contains("#1     +3.000ms (+150.00%) op\"a\" [base=2.000ms (1x), cand=5.000ms (1x)]")
    );
    assert!(text.contains("#2     +1.000ms (    n/a) extra [base=0.000ms (0x), cand=1.000ms (1x)]"));
}
