//! Benchmark report parsing and latency regression comparison.

use std::iter::Peekable;
use std::str::Chars;

use crate::ndjson::parser_helpers::{parse_json_str, skip_whitespace};
use crate::ndjson::skip::{parse_json_u64, skip_value};

/// Latency and memory metrics extracted from a benchmark JSON report.
#[derive(Debug, Clone, PartialEq)]
pub struct BenchReportMetrics {
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub mean_ms: Option<f64>,
    pub rss_kb: Option<u64>,
}

/// Parses a `bench --json` JSON object into `BenchReportMetrics`.
pub fn parse_bench_report(content: &str) -> Result<BenchReportMetrics, String> {
    let trimmed = content.trim();
    let inner = trimmed
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .ok_or_else(|| "expected JSON object".to_string())?;
    let (mut p50, mut p95, mut p99, mut rss) = (None, None, None, None);
    let mut chars = inner.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() || c == ',' {
            chars.next();
            continue;
        }
        let key = parse_json_str(&mut chars)?;
        skip_whitespace(&mut chars);
        if chars.next() != Some(':') {
            return Err(format!("expected ':' after '{}'", key));
        }
        match key.as_str() {
            "p50_ms" => p50 = Some(parse_json_nonneg_f64(&mut chars)?),
            "p95_ms" => p95 = Some(parse_json_nonneg_f64(&mut chars)?),
            "p99_ms" => p99 = Some(parse_json_nonneg_f64(&mut chars)?),
            "rss_kb" => rss = Some(parse_json_u64(&mut chars)?),
            _ => skip_value(&mut chars)?,
        }
    }
    Ok(BenchReportMetrics {
        p50_ms: p50.ok_or("missing required field 'p50_ms'")?,
        p95_ms: p95.ok_or("missing required field 'p95_ms'")?,
        p99_ms: p99.ok_or("missing required field 'p99_ms'")?,
        mean_ms: None,
        rss_kb: rss,
    })
}

fn parse_json_nonneg_f64(chars: &mut Peekable<Chars<'_>>) -> Result<f64, String> {
    skip_whitespace(chars);
    let mut buf = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-') {
            buf.push(c);
            chars.next();
        } else {
            break;
        }
    }
    let val: f64 = buf
        .parse()
        .map_err(|_| format!("invalid number '{}'", buf))?;
    if !val.is_finite() || val < 0.0 {
        return Err(format!("metric must be finite and >= 0, got {}", val));
    }
    Ok(val)
}
