//! Benchmark report parsing and latency regression comparison.

use std::iter::Peekable;
use std::str::Chars;

use crate::histogram::LatencyHistogram;
use crate::ndjson::parse_trace_json_or_ndjson;
use crate::ndjson::parser_helpers::{parse_json_str, skip_whitespace};
use crate::ndjson::skip::{parse_json_u64, skip_value};
use crate::trace::escape_json;

/// Latency and memory metrics extracted from a benchmark JSON report.
#[derive(Debug, Clone, PartialEq)]
pub struct BenchReportMetrics {
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub mean_ms: Option<f64>,
    pub rss_kb: Option<u64>,
}

/// Threshold configuration for comparing baseline and candidate latency reports.
#[derive(Debug, Clone, PartialEq)]
pub struct ComparePolicy {
    pub max_regression_pct: Option<f64>,
    pub max_p99_pct: Option<f64>,
    pub max_mean_pct: Option<f64>,
}

impl Default for ComparePolicy {
    fn default() -> Self {
        Self {
            max_regression_pct: Some(10.0),
            max_p99_pct: None,
            max_mean_pct: None,
        }
    }
}

/// Structured comparison report across p50, p95, and p99 latencies.
#[derive(Debug, Clone, PartialEq)]
pub struct CompareReport {
    pub passed: bool,
    pub max_regression_pct: Option<f64>,
    pub p50_baseline_ms: f64,
    pub p50_candidate_ms: f64,
    pub p50_delta_pct: f64,
    pub p95_baseline_ms: f64,
    pub p95_candidate_ms: f64,
    pub p95_delta_pct: f64,
    pub p99_baseline_ms: f64,
    pub p99_candidate_ms: f64,
    pub p99_delta_pct: f64,
    pub mean_delta_pct: Option<f64>,
    pub violations: Vec<String>,
}

impl CompareReport {
    /// Serializes the comparison report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let limit = self
            .max_regression_pct
            .map_or_else(|| "null".into(), |v| format!("{v:.2}"));
        let viols = self
            .violations
            .iter()
            .map(|v| format!("\"{}\"", escape_json(v)))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"passed\":{},\"max_regression_pct\":{},\"p50_baseline_ms\":{:.4},\"p50_candidate_ms\":{:.4},\"p50_delta_pct\":{:.2},\"p95_baseline_ms\":{:.4},\"p95_candidate_ms\":{:.4},\"p95_delta_pct\":{:.2},\"p99_baseline_ms\":{:.4},\"p99_candidate_ms\":{:.4},\"p99_delta_pct\":{:.2},\"violations\":[{}]}}",
            self.passed, limit, self.p50_baseline_ms, self.p50_candidate_ms, self.p50_delta_pct,
            self.p95_baseline_ms, self.p95_candidate_ms, self.p95_delta_pct,
            self.p99_baseline_ms, self.p99_candidate_ms, self.p99_delta_pct, viols
        )
    }
}

/// Parses a `bench --json`, `LatencySummary`, or trace report into `BenchReportMetrics`.
pub fn parse_bench_report(content: &str) -> Result<BenchReportMetrics, String> {
    let obj_res = parse_object_metrics(content);
    if let Ok(Some(metrics)) = obj_res {
        return Ok(metrics);
    }
    if let Ok(session) = parse_trace_json_or_ndjson(content) {
        let mut hist = LatencyHistogram::new();
        for span in session.spans() {
            hist.record(span.duration_us as f64);
        }
        if let Some(sum) = hist.summarize(None) {
            return Ok(BenchReportMetrics {
                p50_ms: sum.p50_us / 1e3,
                p95_ms: sum.p95_us / 1e3,
                p99_ms: sum.p99_us / 1e3,
                mean_ms: Some(sum.mean_us / 1e3),
                rss_kb: None,
            });
        }
    }
    obj_res?.ok_or_else(|| "missing required latency fields".into())
}

fn parse_object_metrics(content: &str) -> Result<Option<BenchReportMetrics>, String> {
    let trimmed = content.trim();
    let inner = trimmed
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .ok_or_else(|| "expected JSON object".to_string())?;
    let (mut p50_ms, mut p95_ms, mut p99_ms) = (None, None, None);
    let (mut p50_us, mut p95_us, mut p99_us, mut mean_us, mut rss) = (None, None, None, None, None);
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
            "p50_ms" => p50_ms = Some(parse_json_nonneg_f64(&mut chars)?),
            "p95_ms" => p95_ms = Some(parse_json_nonneg_f64(&mut chars)?),
            "p99_ms" => p99_ms = Some(parse_json_nonneg_f64(&mut chars)?),
            "p50_us" => p50_us = Some(parse_json_nonneg_f64(&mut chars)?),
            "p95_us" => p95_us = Some(parse_json_nonneg_f64(&mut chars)?),
            "p99_us" => p99_us = Some(parse_json_nonneg_f64(&mut chars)?),
            "mean_us" => mean_us = Some(parse_json_nonneg_f64(&mut chars)?),
            "rss_kb" => rss = Some(parse_json_u64(&mut chars)?),
            _ => skip_value(&mut chars)?,
        }
    }
    if p50_ms.is_some() || p95_ms.is_some() || p99_ms.is_some() {
        return Ok(Some(BenchReportMetrics {
            p50_ms: p50_ms.ok_or("missing required field 'p50_ms'")?,
            p95_ms: p95_ms.ok_or("missing required field 'p95_ms'")?,
            p99_ms: p99_ms.ok_or("missing required field 'p99_ms'")?,
            mean_ms: mean_us.map(|v| v / 1e3),
            rss_kb: rss,
        }));
    }
    if let (Some(p99), Some(p50)) = (p99_us, p50_us.or(mean_us)) {
        return Ok(Some(BenchReportMetrics {
            p50_ms: p50 / 1e3,
            p95_ms: p95_us.unwrap_or(p99) / 1e3,
            p99_ms: p99 / 1e3,
            mean_ms: mean_us.map(|v| v / 1e3),
            rss_kb: rss,
        }));
    }
    Ok(None)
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
