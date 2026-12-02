//! CLI argument parser for check-gap subcommand.

/// Parsed arguments for `inferprobe check-gap`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckGapArgs {
    pub trace_file: String,
    pub max_gap_ms: f64,
    pub json: bool,
}

/// Parses `inferprobe check-gap <trace.json> --max-gap-ms X [--json]`.
pub fn parse_check_gap(args: &[String]) -> Result<CheckGapArgs, String> {
    let (mut trace, mut max_gap_ms, mut json, mut i) = (None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--max-gap-ms" => {
                super::set_nonneg_flag(&mut max_gap_ms, args, &mut i, "--max-gap-ms")?
            }
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            other if other.starts_with('-') => {
                return Err(format!("unknown check-gap flag '{other}'"))
            }
            p if trace.is_some() => return Err(format!("unexpected check-gap argument '{p}'")),
            p => (trace, i) = (Some(p.to_string()), i + 1),
        }
    }
    Ok(CheckGapArgs {
        trace_file: trace.ok_or("check-gap requires <trace.json>")?,
        max_gap_ms: max_gap_ms.ok_or("check-gap requires --max-gap-ms <X>")?,
        json,
    })
}
