//! RFC 4180 CSV exporter for execution trace spans.

#[cfg(test)]
mod tests;

use std::fmt::Write;

use crate::trace::Span;

const CSV_HEADER: &str = "name,start_us,duration_ms,rss_kb";

fn escape_csv_field(field: &str) -> String {
    if !field.contains([',', '"', '\n', '\r']) {
        return field.to_string();
    }
    let mut out = String::with_capacity(field.len() + 2);
    out.push('"');
    for ch in field.chars() {
        if ch == '"' {
            out.push('"');
        }
        out.push(ch);
    }
    out.push('"');
    out
}

/// Exports `spans` as RFC 4180 CSV with header `name,start_us,duration_ms,rss_kb`.
pub fn spans_to_csv(spans: &[Span]) -> Result<String, String> {
    if spans.is_empty() {
        return Err("cannot export CSV: trace contains no spans".into());
    }
    let mut out = String::with_capacity(CSV_HEADER.len() + 1 + spans.len() * 48);
    out.push_str(CSV_HEADER);
    out.push('\n');
    for span in spans {
        let duration_ms = (span.duration_us as f64) / 1000.0;
        let _ = writeln!(
            out,
            "{},{},{:.3},{}",
            escape_csv_field(&span.name),
            span.start_us,
            duration_ms,
            span.rss_kb,
        );
    }
    Ok(out)
}
