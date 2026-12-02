//! CLI argument parser for tail-latency subcommand.

/// Parsed arguments for `inferprobe tail-latency`.
#[derive(Debug, Clone, PartialEq)]
pub struct TailLatencyArgs {
    pub trace_file: String,
    pub limit: usize,
    pub json: bool,
}

/// Parses `inferprobe tail-latency <trace.json> [--limit N] [--json]`.
pub fn parse_tail_latency(args: &[String]) -> Result<TailLatencyArgs, String> {
    let (trace_file, limit, json) = super::parse_trace_limit_args(args, "tail-latency")?;
    Ok(TailLatencyArgs {
        trace_file,
        limit,
        json,
    })
}
