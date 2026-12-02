//! Deterministic span name prefix normalization for execution traces.

mod format;
#[cfg(test)]
mod tests;

pub use format::format_renamed_spans_json;

use crate::trace::Span;

/// Summary counts and spans returned by [`rename_span_prefixes`].
#[derive(Debug, Clone, PartialEq)]
pub struct RenameSpansReport {
    pub total_spans: usize,
    pub renamed_count: usize,
    pub unchanged_count: usize,
    pub from_prefix: String,
    pub to_prefix: String,
    pub spans: Vec<Span>,
}

fn validate_prefix(prefix: &str, label: &str, allow_empty: bool) -> Result<(), String> {
    if prefix.is_empty() && !allow_empty {
        return Err(format!("{label} must not be empty"));
    }
    if !prefix.is_empty() && prefix.trim().is_empty() {
        return Err(format!("{label} must not be whitespace-only"));
    }
    if prefix.chars().any(char::is_control) {
        return Err(format!("{label} must not contain control characters"));
    }
    Ok(())
}

/// Rewrites span names matching `from_prefix` to `to_prefix`, preserving order and metadata.
pub fn rename_span_prefixes(
    spans: &[Span],
    from_prefix: &str,
    to_prefix: &str,
) -> Result<RenameSpansReport, String> {
    if spans.is_empty() {
        return Err("cannot rename spans: trace contains no spans".into());
    }
    validate_prefix(from_prefix, "from_prefix", false)?;
    validate_prefix(to_prefix, "to_prefix", true)?;
    let (mut renamed_count, mut out) = (0usize, Vec::with_capacity(spans.len()));
    for span in spans {
        let mut next = span.clone();
        if let Some(rest) = span.name.strip_prefix(from_prefix) {
            let candidate = format!("{to_prefix}{rest}");
            if candidate.trim().is_empty() {
                return Err(format!("renaming '{}' produces empty span name", span.name));
            }
            if candidate != span.name {
                next.name = candidate;
                renamed_count += 1;
            }
        }
        out.push(next);
    }
    Ok(RenameSpansReport {
        total_spans: spans.len(),
        renamed_count,
        unchanged_count: spans.len() - renamed_count,
        from_prefix: from_prefix.to_string(),
        to_prefix: to_prefix.to_string(),
        spans: out,
    })
}
