//! CLI argument parser for timeline subcommand.

/// Parsed arguments for `inferprobe timeline`.
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineArgs {
    pub trace_file: String,
    pub json: bool,
}

/// Parses `inferprobe timeline <trace.json> [--json]`.
pub fn parse_timeline(args: &[String]) -> Result<TimelineArgs, String> {
    let (trace_file, json) = super::parse_input_json_args(args, "timeline", "<trace.json>")?;
    Ok(TimelineArgs { trace_file, json })
}
