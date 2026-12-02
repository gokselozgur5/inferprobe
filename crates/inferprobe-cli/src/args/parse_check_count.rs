//! CLI argument parser for check-count subcommand.

/// Parsed arguments for `inferprobe check-count`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckCountArgs {
    pub trace_file: String,
    pub min_count: Option<usize>,
    pub max_count: Option<usize>,
    pub json: bool,
}

/// Parses `inferprobe check-count <trace.json> [--min N] [--max M] [--json]`.
pub fn parse_check_count(args: &[String]) -> Result<CheckCountArgs, String> {
    let (mut min_count, mut max_count) = (None, None);
    let (trace_file, json) =
        super::parse_trace_flag_args(args, "check-count", |a, i| match a[*i].as_str() {
            "--min" => super::set_pos_usize(&mut min_count, a, i, "--min").map(|()| true),
            "--max" => super::set_pos_usize(&mut max_count, a, i, "--max").map(|()| true),
            _ => Ok(false),
        })?;
    if min_count.is_none() && max_count.is_none() {
        return Err("check-count requires --min or --max".into());
    }
    if let Some((min, max)) = min_count.zip(max_count).filter(|(a, b)| a > b) {
        return Err(format!("--min ({min}) must be <= --max ({max})"));
    }
    Ok(CheckCountArgs {
        trace_file,
        min_count,
        max_count,
        json,
    })
}
