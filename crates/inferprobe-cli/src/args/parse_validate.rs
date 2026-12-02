//! CLI argument parser for validate subcommand.

/// Parsed arguments for `inferprobe validate`.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidateArgs {
    pub trace_file: String,
    pub json: bool,
}

/// Parses `inferprobe validate <trace.json> [--json]`.
pub fn parse_validate(args: &[String]) -> Result<ValidateArgs, String> {
    let (trace_file, json) = super::parse_input_json_args(args, "validate", "<trace.json>")?;
    Ok(ValidateArgs { trace_file, json })
}
