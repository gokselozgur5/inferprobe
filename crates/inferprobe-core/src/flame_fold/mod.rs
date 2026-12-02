//! Folded-stack flamegraph exporter for execution trace spans.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::trace::Span;

fn sanitize_span_name(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .collect()
}

/// Aggregates total duration in microseconds per sanitized span name in ascending order.
pub fn spans_to_folded(spans: &[Span]) -> Result<String, String> {
    if spans.is_empty() {
        return Err("cannot export folded stacks: trace contains no spans".into());
    }
    let mut totals: BTreeMap<String, u128> = BTreeMap::new();
    for span in spans {
        *totals.entry(sanitize_span_name(&span.name)).or_insert(0) += u128::from(span.duration_us);
    }
    let mut out = String::new();
    for (name, duration_us) in totals {
        let _ = writeln!(out, "{name} {duration_us}");
    }
    Ok(out)
}
