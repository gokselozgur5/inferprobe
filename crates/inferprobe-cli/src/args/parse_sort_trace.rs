//! CLI argument parser for sort-trace subcommand.

/// Parsed arguments for `inferprobe sort-trace`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortTraceArgs {
    pub trace_file: String,
    pub out_file: Option<String>,
    pub json: bool,
}

/// Parses `inferprobe sort-trace <trace.json> [--out <path>] [--json]`.
pub fn parse_sort_trace(args: &[String]) -> Result<SortTraceArgs, String> {
    let (trace_file, out_file, json) = super::parse_trace_out_impl(args, "sort-trace", true)?;
    Ok(SortTraceArgs {
        trace_file,
        out_file,
        json,
    })
}
