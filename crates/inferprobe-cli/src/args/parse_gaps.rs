//! CLI argument parser for gaps subcommand.

/// Parsed arguments for `inferprobe gaps`.
#[derive(Debug, Clone, PartialEq)]
pub struct GapsArgs {
    pub trace_file: String,
    pub min_gap_ms: f64,
    pub limit: usize,
    pub json: bool,
}

/// Parses `inferprobe gaps <trace.json> [--min-gap-ms X] [--limit N] [--json]`.
pub fn parse_gaps(args: &[String]) -> Result<GapsArgs, String> {
    let (mut trace_file, mut min_gap_ms, mut limit, mut json, mut i) = (None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--min-gap-ms" => {
                super::set_nonneg_flag(&mut min_gap_ms, args, &mut i, "--min-gap-ms")?
            }
            "--limit" if limit.is_some() => return Err("duplicate flag '--limit'".into()),
            "--limit" => limit = Some(super::parse_limit(args, &mut i)?),
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            other if other.starts_with('-') => return Err(format!("unknown gaps flag '{other}'")),
            path if trace_file.is_some() => {
                return Err(format!("unexpected gaps argument '{path}'"));
            }
            path => (trace_file, i) = (Some(path.to_string()), i + 1),
        }
    }
    Ok(GapsArgs {
        trace_file: trace_file.ok_or("gaps requires <trace.json>")?,
        min_gap_ms: min_gap_ms.unwrap_or(0.0),
        limit: limit.unwrap_or(10),
        json,
    })
}
