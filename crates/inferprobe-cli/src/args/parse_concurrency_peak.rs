//! CLI argument parser for concurrency-peak subcommand.

/// Parsed arguments for `inferprobe concurrency-peak`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConcurrencyPeakArgs {
    pub trace_file: String,
    pub max_concurrent: Option<usize>,
    pub json: bool,
}

/// Parses `inferprobe concurrency-peak <trace.json> [--max-concurrent N] [--json]`.
pub fn parse_concurrency_peak(args: &[String]) -> Result<ConcurrencyPeakArgs, String> {
    let (mut trace_file, mut max_concurrent, mut json, mut i) = (None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--max-concurrent" if max_concurrent.is_some() => {
                return Err("duplicate flag '--max-concurrent'".into());
            }
            "--max-concurrent" => {
                max_concurrent = Some(super::parse_pos_usize(args, &mut i, "--max-concurrent")?);
            }
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            other if other.starts_with('-') => {
                return Err(format!("unknown concurrency-peak flag '{other}'"));
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected concurrency-peak argument '{path}'"));
            }
            path => (trace_file, i) = (Some(path.to_string()), i + 1),
        }
    }
    Ok(ConcurrencyPeakArgs {
        trace_file: trace_file.ok_or("concurrency-peak requires <trace.json>")?,
        max_concurrent,
        json,
    })
}
