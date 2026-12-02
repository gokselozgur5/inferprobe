//! Unit tests for RFC 4180 CSV trace export.

use super::*;

#[test]
fn test_spans_to_csv_rejects_empty_and_formats_rows() {
    let err = spans_to_csv(&[]).unwrap_err();
    assert!(err.contains("no spans"));

    let spans = vec![
        Span::new("preprocess", "input", 0, 150, "cpu", 4096),
        Span::new("forward", "model", 150, 2500, "gpu:0", 8192),
        Span::new("zero_dur", "misc", 2650, 0, "cpu", 0),
    ];
    assert_eq!(
        spans_to_csv(&spans).unwrap(),
        concat!(
            "name,start_us,duration_ms,rss_kb\n",
            "preprocess,0,0.150,4096\n",
            "forward,150,2.500,8192\n",
            "zero_dur,2650,0.000,0\n",
        )
    );
}
