//! CLI argument parser for check-total subcommand.

/// Parsed arguments for `inferprobe check-total`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckTotalArgs {
    pub trace_file: String,
    pub max_total_ms: f64,
    pub json: bool,
}

/// Parses `inferprobe check-total <trace.json> --max-total-ms X [--json]`.
pub fn parse_check_total(args: &[String]) -> Result<CheckTotalArgs, String> {
    let (trace_file, max_total_ms, json) =
        super::parse_trace_nonneg_args(args, "check-total", "--max-total-ms")?;
    Ok(CheckTotalArgs {
        trace_file,
        max_total_ms,
        json,
    })
}
