//! Strict JSON parser for latency arrays and `{"samples_ms": [...]}` objects.

use std::iter::Peekable;
use std::str::Chars;

use crate::ndjson::parser_helpers::{parse_json_nonneg_f64, skip_whitespace};

/// Parses a JSON array of numbers or an object containing `"samples_ms"`.
pub fn parse_latency_samples(content: &str) -> Result<Vec<f64>, String> {
    let mut chars = content.chars().peekable();
    skip_whitespace(&mut chars);
    let samples = match chars.peek() {
        Some('[') => parse_number_array(&mut chars)?,
        _ => return Err("expected JSON array or object with 'samples_ms'".into()),
    };
    skip_whitespace(&mut chars);
    if let Some(extra) = chars.next() {
        return Err(format!("unexpected trailing character '{extra}'"));
    }
    Ok(samples)
}

fn parse_number_array(chars: &mut Peekable<Chars<'_>>) -> Result<Vec<f64>, String> {
    if chars.next() != Some('[') {
        return Err("expected '['".into());
    }
    skip_whitespace(chars);
    if chars.peek() == Some(&']') {
        chars.next();
        return Err("samples array cannot be empty".into());
    }
    let mut vals = Vec::new();
    loop {
        vals.push(parse_json_nonneg_f64(chars)?);
        skip_whitespace(chars);
        match chars.next() {
            Some(',') => {}
            Some(']') => return Ok(vals),
            Some(c) => return Err(format!("unexpected '{c}' in samples array")),
            None => return Err("unterminated samples array".into()),
        }
    }
}
