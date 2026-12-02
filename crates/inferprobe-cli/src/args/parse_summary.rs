//! CLI argument parser for summary subcommand.

/// Parsed arguments for `inferprobe summary`.
#[derive(Debug, Clone, PartialEq)]
pub struct SummaryArgs {
    pub trace_file: String,
    pub json: bool,
}

/// Parses `inferprobe summary <trace.json> [--json]`.
pub fn parse_summary(args: &[String]) -> Result<SummaryArgs, String> {
    let (trace_file, json) = super::parse_input_json_args(args, "summary", "<trace.json>")?;
    Ok(SummaryArgs { trace_file, json })
}
