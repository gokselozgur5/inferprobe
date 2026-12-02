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

#[test]
fn test_spans_to_csv_rfc4180_escaping() {
    let spans = vec![
        Span::new("plain", "s", 1, 1000, "cpu", 10),
        Span::new("a,b", "s", 2, 1000, "cpu", 20),
        Span::new("say \"hi\"", "s", 3, 1000, "cpu", 30),
        Span::new("line1\nline2", "s", 4, 1000, "cpu", 40),
        Span::new("cr\rval", "s", 5, 1000, "cpu", 50),
        Span::new("a,\"b\"\r\nc", "s", 6, 1000, "cpu", 60),
        Span::new("", "s", 7, 1000, "cpu", 70),
    ];
    assert_eq!(
        spans_to_csv(&spans).unwrap(),
        concat!(
            "name,start_us,duration_ms,rss_kb\n",
            "plain,1,1.000,10\n",
            "\"a,b\",2,1.000,20\n",
            "\"say \"\"hi\"\"\",3,1.000,30\n",
            "\"line1\nline2\",4,1.000,40\n",
            "\"cr\rval\",5,1.000,50\n",
            "\"a,\"\"b\"\"\r\nc\",6,1.000,60\n",
            ",7,1.000,70\n",
        )
    );
}
