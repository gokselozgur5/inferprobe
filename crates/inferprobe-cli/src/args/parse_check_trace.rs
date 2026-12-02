//! CLI argument parser for check-trace subcommand.

/// Parsed arguments for `inferprobe check-trace`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckTraceArgs {
    pub trace_file: String,
    pub max_span_ms: Option<f64>,
    pub max_rss_mb: Option<f64>,
    pub json: bool,
}

/// Parses `inferprobe check-trace <trace.json> [--max-span-ms X] [--max-rss-mb M] [--json]`.
pub fn parse_check_trace(args: &[String]) -> Result<CheckTraceArgs, String> {
    let (mut trace_file, mut max_span_ms, mut max_rss_mb, mut json, mut i) =
        (None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--max-span-ms" => {
                super::set_nonneg_flag(&mut max_span_ms, args, &mut i, "--max-span-ms")?
            }
            "--max-rss-mb" => {
                super::set_nonneg_flag(&mut max_rss_mb, args, &mut i, "--max-rss-mb")?
            }
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown check-trace flag '{other}'"))
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected check-trace argument '{path}'"))
            }
            path => {
                trace_file = Some(path.to_string());
                i += 1;
            }
        }
    }
    let trace_file = trace_file.ok_or("check-trace requires <trace.json>")?;
    if max_span_ms.is_none() && max_rss_mb.is_none() {
        return Err("check-trace requires --max-span-ms or --max-rss-mb".into());
    }
    Ok(CheckTraceArgs {
        trace_file,
        max_span_ms,
        max_rss_mb,
        json,
    })
}
