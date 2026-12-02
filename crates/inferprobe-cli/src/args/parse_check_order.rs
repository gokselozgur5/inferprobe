//! CLI argument parser for check-order subcommand.

/// Parsed arguments for `inferprobe check-order`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckOrderArgs {
    pub trace_file: String,
    pub json: bool,
}

/// Parses `inferprobe check-order <trace.json> [--json]`.
pub fn parse_check_order(args: &[String]) -> Result<CheckOrderArgs, String> {
    let (trace_file, json) = super::parse_input_json_args(args, "check-order", "<trace.json>")?;
    Ok(CheckOrderArgs { trace_file, json })
}
