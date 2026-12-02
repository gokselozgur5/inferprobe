use super::*;

#[test]
fn test_validate_trace_accepts_json_ndjson_chrome_and_zero_dur() {
    let json = r#"{"spans":[{"name":"prep","stage":"in","start_us":0,"duration_us":0},{"name":"infer","stage":"gpu","start_us":0,"duration_us":1200},{"name":"infer","stage":"gpu","start_us":1200,"duration_us":800}]}"#;
    let rep = validate_trace(json);
    assert_eq!(
        rep,
        ValidateReport {
            valid: true,
            span_count: 3,
            unique_names: 2,
            error: None
        }
    );

    let ndjson = "{\"name\":\"a\",\"stage\":\"s\",\"start_us\":0,\"duration_us\":10}\n{\"name\":\"b\",\"stage\":\"s\",\"start_us\":10,\"duration_us\":20}\n";
    let rep_nd = validate_trace(ndjson);
    assert!(rep_nd.valid && rep_nd.span_count == 2 && rep_nd.unique_names == 2);

    let chrome = r#"{"traceEvents":[{"name":"op","cat":"c","ph":"X","ts":0,"dur":500}]}"#;
    let rep_ch = validate_trace(chrome);
    assert!(rep_ch.valid && rep_ch.span_count == 1 && rep_ch.unique_names == 1);
}

#[test]
fn test_validate_trace_rejects_empty_malformed_names_and_durations() {
    for raw in ["", "   ", "{bad", "{\"spans\":[]}", "{\"traceEvents\":[]}"] {
        let rep = validate_trace(raw);
        assert!(
            !rep.valid && rep.span_count == 0 && rep.error.is_some(),
            "raw={raw}"
        );
    }
    let neg_dur = r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":-5}]}"#;
    assert!(!validate_trace(neg_dur).valid);

    let empty_name = r#"{"spans":[{"name":"  ","stage":"s","start_us":0,"duration_us":10},{"name":"ok","stage":"s","start_us":10,"duration_us":10}]}"#;
    let rep = validate_trace(empty_name);
    assert!(!rep.valid && rep.span_count == 2 && rep.unique_names == 1);
    assert!(rep.error.as_deref().unwrap().contains("empty name"));

    assert!(is_valid_duration_ms(0.0) && !is_valid_duration_ms(-0.1));
    assert!(!is_valid_duration_ms(f64::NAN) && !is_valid_duration_ms(f64::INFINITY));
}

#[test]
fn test_validate_report_formatters_and_escaping() {
    let ok =
        validate_trace(r#"{"spans":[{"name":"a","stage":"s","start_us":0,"duration_us":10}]}"#);
    assert_eq!(
        ok.to_json(),
        "{\"valid\":true,\"span_count\":1,\"unique_names\":1,\"error\":null}"
    );
    assert_eq!(
        ok.to_text(),
        "inferprobe validate (spans=1, unique_names=1)\nSTATUS: VALID\n"
    );

    let err = ValidateReport {
        valid: false,
        span_count: 2,
        unique_names: 1,
        error: Some("bad \"quote\"\nline".into()),
    };
    assert_eq!(
        err.to_json(),
        "{\"valid\":false,\"span_count\":2,\"unique_names\":1,\"error\":\"bad \\\"quote\\\"\\nline\"}"
    );
    let txt = err.to_text();
    assert!(txt.contains("inferprobe validate (spans=2, unique_names=1)"));
    assert!(txt.contains("error: bad \"quote\"\nline") && txt.contains("STATUS: INVALID"));
}
