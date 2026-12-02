//! Strict JSON parser for latency arrays and `{"samples_ms": [...]}` objects.

use std::iter::Peekable;
use std::str::Chars;

use crate::ndjson::parser_helpers::{parse_json_nonneg_f64, parse_json_str, skip_whitespace};
use crate::ndjson::skip::skip_value;

/// Parses a JSON array of numbers or an object containing `"samples_ms"`.
pub fn parse_latency_samples(content: &str) -> Result<Vec<f64>, String> {
    let mut chars = content.chars().peekable();
    skip_whitespace(&mut chars);
    let samples = match chars.peek() {
        Some('[') => parse_number_array(&mut chars)?,
        Some('{') => parse_samples_object(&mut chars)?,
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

fn parse_samples_object(chars: &mut Peekable<Chars<'_>>) -> Result<Vec<f64>, String> {
    chars.next();
    skip_whitespace(chars);
    if chars.peek() == Some(&'}') {
        chars.next();
        return Err("missing required field 'samples_ms'".into());
    }
    let mut samples = None;
    loop {
        skip_whitespace(chars);
        let key = parse_json_str(chars)?;
        skip_whitespace(chars);
        if chars.next() != Some(':') {
            return Err(format!("expected ':' after '{key}'"));
        }
        if key == "samples_ms" {
            if samples.is_some() {
                return Err("duplicate field 'samples_ms'".into());
            }
            samples = Some(parse_number_array(chars)?);
        } else {
            skip_value(chars)?;
        }
        skip_whitespace(chars);
        match chars.next() {
            Some(',') => {}
            Some('}') => break,
            Some(c) => return Err(format!("unexpected '{c}' in JSON object")),
            None => return Err("unterminated JSON object".into()),
        }
    }
    samples.ok_or_else(|| "missing required field 'samples_ms'".into())
}
